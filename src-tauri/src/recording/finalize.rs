use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::error::Result;

/// Index boxes larger than this are not something Hapiy writes; the file is treated as damaged.
const MAX_INDEX_BOX: u64 = 64 << 20;
const NON_SYNC_SAMPLE: u32 = 0x0001_0000;
const TRACK_ENABLED: u32 = 0x1;
const TRACK_IN_MOVIE: u32 = 0x2;

/// Rewrites a fragmented MP4 as a regular MP4 without re-encoding: the sample data is copied
/// as is and only the index is rebuilt, which takes seconds even for long recordings. Tracks
/// keep their order, so the mixed audio stays first. A fragment cut short by a crash is left
/// out instead of failing the whole file.
pub fn to_regular_mp4(source: &Path, target: &Path) -> Result<()> {
    let mut input = BufReader::new(File::open(source)?);
    let layout = read_layout(&mut input)?;
    let movie = Movie::parse(&layout.moov)?;
    let (tracks, segments) = collect_samples(&movie, &layout.fragments);

    let data_len: u64 = segments.iter().map(|segment| segment.len).sum();
    let mdat_header_len = if data_len + 8 > u64::from(u32::MAX) { 16 } else { 8 };
    let ftyp = ftyp();
    let index_len = |wide| rebuild_moov(&layout.moov, &movie, &tracks, 0, wide).map(|moov| moov.len() as u64);
    let data_start = |moov_len: u64| ftyp.len() as u64 + moov_len + mdat_header_len;
    let wide = data_start(index_len(false)?) + data_len > u64::from(u32::MAX);
    let moov = rebuild_moov(&layout.moov, &movie, &tracks, data_start(index_len(wide)?), wide)?;

    let mut output = BufWriter::new(File::create(target)?);
    output.write_all(&ftyp)?;
    output.write_all(&moov)?;
    if mdat_header_len == 16 {
        output.write_all(&1u32.to_be_bytes())?;
        output.write_all(b"mdat")?;
        output.write_all(&(data_len + 16).to_be_bytes())?;
    } else {
        output.write_all(&(data_len as u32 + 8).to_be_bytes())?;
        output.write_all(b"mdat")?;
    }
    for segment in &segments {
        input.seek(SeekFrom::Start(segment.start))?;
        let copied = io::copy(&mut (&mut input).take(segment.len), &mut output)?;
        if copied != segment.len {
            return Err(invalid("sample data ended early").into());
        }
    }
    output.flush()?;
    Ok(())
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

// ---------------------------------------------------------------------------------------------
// Reading boxes

struct Header {
    kind: [u8; 4],
    start: u64,
    header_len: u64,
    size: u64,
}

/// Reads the box header at `start`, or `None` when the box does not fit in the file.
fn read_header(input: &mut (impl Read + Seek), start: u64, file_len: u64) -> io::Result<Option<Header>> {
    if file_len.saturating_sub(start) < 8 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(start))?;
    let mut bytes = [0u8; 8];
    input.read_exact(&mut bytes)?;
    let kind = [bytes[4], bytes[5], bytes[6], bytes[7]];
    let (size, header_len) = match u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) {
        0 => (file_len - start, 8),
        1 => {
            if file_len - start < 16 {
                return Ok(None);
            }
            let mut large = [0u8; 8];
            input.read_exact(&mut large)?;
            (u64::from_be_bytes(large), 16)
        }
        size => (u64::from(size), 8),
    };
    if size < header_len || size > file_len - start {
        return Ok(None);
    }
    Ok(Some(Header { kind, start, header_len, size }))
}

fn read_payload(input: &mut (impl Read + Seek), header: &Header) -> io::Result<Vec<u8>> {
    let len = header.size - header.header_len;
    if len > MAX_INDEX_BOX {
        return Err(invalid("index box too large"));
    }
    input.seek(SeekFrom::Start(header.start + header.header_len))?;
    let mut payload = vec![0; len as usize];
    input.read_exact(&mut payload)?;
    Ok(payload)
}

struct Segment {
    start: u64,
    len: u64,
}

struct Fragment {
    moof_start: u64,
    moof: Vec<u8>,
    data: Segment,
}

struct Layout {
    moov: Vec<u8>,
    fragments: Vec<Fragment>,
}

fn read_layout(input: &mut (impl Read + Seek)) -> io::Result<Layout> {
    let file_len = input.seek(SeekFrom::End(0))?;
    let mut moov = None;
    let mut fragments = Vec::new();
    let mut moof: Option<(u64, Vec<u8>)> = None;
    let mut offset = 0;
    while let Some(header) = read_header(input, offset, file_len)? {
        match &header.kind {
            b"moov" => moov = Some(read_payload(input, &header)?),
            b"moof" => moof = Some((header.start, read_payload(input, &header)?)),
            b"mdat" => {
                if let Some((moof_start, moof)) = moof.take() {
                    let data = Segment { start: header.start + header.header_len, len: header.size - header.header_len };
                    fragments.push(Fragment { moof_start, moof, data });
                }
            }
            _ => {}
        }
        offset = header.start + header.size;
    }
    Ok(Layout { moov: moov.ok_or_else(|| invalid("no moov box"))?, fragments })
}

struct Child<'a> {
    kind: [u8; 4],
    payload: &'a [u8],
    whole: &'a [u8],
}

fn children(data: &[u8]) -> io::Result<Vec<Child<'_>>> {
    let mut boxes = Vec::new();
    let mut offset = 0;
    while offset + 8 <= data.len() {
        let mut fields = Fields::new(&data[offset..]);
        let size = fields.u32()?;
        let kind = fields.kind()?;
        let (size, header_len) = match size {
            0 => ((data.len() - offset) as u64, 8),
            1 => (fields.u64()?, 16),
            size => (u64::from(size), 8),
        };
        if size < header_len || size > (data.len() - offset) as u64 {
            return Err(invalid("box exceeds its parent"));
        }
        let end = offset + size as usize;
        boxes.push(Child { kind, payload: &data[offset + header_len as usize..end], whole: &data[offset..end] });
        offset = end;
    }
    Ok(boxes)
}

fn find_child<'a>(data: &'a [u8], kind: &[u8; 4]) -> io::Result<&'a [u8]> {
    children(data)?
        .into_iter()
        .find(|child| &child.kind == kind)
        .map(|child| child.payload)
        .ok_or_else(|| invalid("missing box"))
}

/// Reads big-endian fields from a box payload.
struct Fields<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Fields<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let bytes = self
            .data
            .get(self.position..self.position + N)
            .ok_or_else(|| invalid("box too short"))?;
        self.position += N;
        Ok(bytes.try_into().expect("slice has N bytes"))
    }

    fn u32(&mut self) -> io::Result<u32> {
        self.take().map(u32::from_be_bytes)
    }

    fn i32(&mut self) -> io::Result<i32> {
        self.take().map(i32::from_be_bytes)
    }

    fn u64(&mut self) -> io::Result<u64> {
        self.take().map(u64::from_be_bytes)
    }

    fn kind(&mut self) -> io::Result<[u8; 4]> {
        self.take()
    }

    /// Version and flags of a full box.
    fn full_header(&mut self) -> io::Result<(u8, u32)> {
        let word = self.u32()?;
        Ok(((word >> 24) as u8, word & 0x00FF_FFFF))
    }

    fn skip(&mut self, len: usize) -> io::Result<()> {
        if self.position + len > self.data.len() {
            return Err(invalid("box too short"));
        }
        self.position += len;
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// Collecting samples

#[derive(Clone, Copy, Default)]
struct Defaults {
    duration: u32,
    size: u32,
    flags: u32,
}

struct Movie {
    timescale: u32,
    /// Track id and media timescale, in file order.
    tracks: Vec<(u32, u32)>,
    defaults: HashMap<u32, Defaults>,
}

impl Movie {
    fn parse(moov: &[u8]) -> io::Result<Self> {
        let mut timescale = 0;
        let mut tracks = Vec::new();
        let mut defaults = HashMap::new();
        for child in children(moov)? {
            match &child.kind {
                b"mvhd" => {
                    let mut fields = Fields::new(child.payload);
                    let (version, _) = fields.full_header()?;
                    fields.skip(if version == 1 { 16 } else { 8 })?;
                    timescale = fields.u32()?;
                }
                b"trak" => {
                    let mut tkhd = Fields::new(find_child(child.payload, b"tkhd")?);
                    let (version, _) = tkhd.full_header()?;
                    tkhd.skip(if version == 1 { 16 } else { 8 })?;
                    let id = tkhd.u32()?;

                    let mut mdhd = Fields::new(find_child(find_child(child.payload, b"mdia")?, b"mdhd")?);
                    let (version, _) = mdhd.full_header()?;
                    mdhd.skip(if version == 1 { 16 } else { 8 })?;
                    tracks.push((id, mdhd.u32()?));
                }
                b"mvex" => {
                    for trex in children(child.payload)?.into_iter().filter(|box_| &box_.kind == b"trex") {
                        let mut fields = Fields::new(trex.payload);
                        fields.full_header()?;
                        let id = fields.u32()?;
                        fields.skip(4)?;
                        let duration = fields.u32()?;
                        let size = fields.u32()?;
                        let flags = fields.u32()?;
                        defaults.insert(id, Defaults { duration, size, flags });
                    }
                }
                _ => {}
            }
        }
        if timescale == 0 || tracks.iter().any(|&(_, scale)| scale == 0) {
            return Err(invalid("missing timescale"));
        }
        Ok(Self { timescale, tracks, defaults })
    }
}

#[derive(Clone, Copy)]
struct Sample {
    duration: u32,
    size: u32,
    flags: u32,
    composition_offset: i32,
}

struct Chunk {
    samples: u32,
    /// Position of the chunk's data inside the output mdat payload.
    offset: u64,
}

#[derive(Default)]
struct TrackSamples {
    samples: Vec<Sample>,
    chunks: Vec<Chunk>,
}

impl TrackSamples {
    fn duration(&self) -> u64 {
        self.samples.iter().map(|sample| u64::from(sample.duration)).sum()
    }
}

struct Run {
    track_id: u32,
    start: u64,
    samples: Vec<Sample>,
}

/// Gathers every track's samples. Fragments are taken whole, up to the first one that does not
/// parse or whose data is missing.
fn collect_samples(movie: &Movie, fragments: &[Fragment]) -> (HashMap<u32, TrackSamples>, Vec<Segment>) {
    let mut tracks: HashMap<u32, TrackSamples> = movie.tracks.iter().map(|&(id, _)| (id, Default::default())).collect();
    let mut segments = Vec::new();
    let mut output_offset = 0;
    for fragment in fragments {
        let Ok(runs) = parse_fragment(fragment, &movie.defaults) else {
            break;
        };
        for run in runs {
            let Some(track) = tracks.get_mut(&run.track_id) else {
                continue;
            };
            track.chunks.push(Chunk {
                samples: run.samples.len() as u32,
                offset: output_offset + (run.start - fragment.data.start),
            });
            track.samples.extend(run.samples);
        }
        segments.push(Segment { start: fragment.data.start, len: fragment.data.len });
        output_offset += fragment.data.len;
    }
    (tracks, segments)
}

fn parse_fragment(fragment: &Fragment, defaults: &HashMap<u32, Defaults>) -> io::Result<Vec<Run>> {
    let data_end = fragment.data.start + fragment.data.len;
    let mut runs = Vec::new();
    let mut previous_end = None;
    for traf in children(&fragment.moof)?.into_iter().filter(|box_| &box_.kind == b"traf") {
        let traf_boxes = children(traf.payload)?;
        let tfhd = traf_boxes.iter().find(|box_| &box_.kind == b"tfhd").ok_or_else(|| invalid("traf without tfhd"))?;
        let mut fields = Fields::new(tfhd.payload);
        let (_, flags) = fields.full_header()?;
        let track_id = fields.u32()?;
        let mut track = defaults.get(&track_id).copied().unwrap_or_default();
        let base_offset = (flags & 0x1 != 0).then(|| fields.u64()).transpose()?;
        if flags & 0x2 != 0 {
            fields.skip(4)?;
        }
        if flags & 0x8 != 0 {
            track.duration = fields.u32()?;
        }
        if flags & 0x10 != 0 {
            track.size = fields.u32()?;
        }
        if flags & 0x20 != 0 {
            track.flags = fields.u32()?;
        }
        let base = match base_offset {
            Some(offset) => offset,
            None if flags & 0x2_0000 != 0 => fragment.moof_start,
            None => previous_end.unwrap_or(fragment.moof_start),
        };

        let mut next = base;
        for trun in traf_boxes.iter().filter(|box_| &box_.kind == b"trun") {
            let mut fields = Fields::new(trun.payload);
            let (_, flags) = fields.full_header()?;
            let count = fields.u32()?;
            let start = if flags & 0x1 != 0 { base.checked_add_signed(i64::from(fields.i32()?)) } else { Some(next) }
                .ok_or_else(|| invalid("data offset before the file"))?;
            let first_flags = (flags & 0x4 != 0).then(|| fields.u32()).transpose()?;

            let mut samples = Vec::with_capacity(count.min(1 << 16) as usize);
            for index in 0..count {
                let duration = if flags & 0x100 != 0 { fields.u32()? } else { track.duration };
                let size = if flags & 0x200 != 0 { fields.u32()? } else { track.size };
                let sample_flags = if flags & 0x400 != 0 { fields.u32()? } else { track.flags };
                let composition_offset = if flags & 0x800 != 0 { fields.i32()? } else { 0 };
                let flags = if index == 0 { first_flags.unwrap_or(sample_flags) } else { sample_flags };
                samples.push(Sample { duration, size, flags, composition_offset });
            }

            let end = start + samples.iter().map(|sample| u64::from(sample.size)).sum::<u64>();
            if start < fragment.data.start || end > data_end {
                return Err(invalid("sample data outside its mdat"));
            }
            next = end;
            if !samples.is_empty() {
                runs.push(Run { track_id, start, samples });
            }
        }
        previous_end = Some(next);
    }
    Ok(runs)
}

// ---------------------------------------------------------------------------------------------
// Writing the index

fn make_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(payload.len() + 8);
    bytes.extend_from_slice(&(payload.len() as u32 + 8).to_be_bytes());
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
    bytes
}

fn full_box(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut payload = (u32::from(version) << 24 | flags).to_be_bytes().to_vec();
    payload.extend_from_slice(body);
    make_box(kind, &payload)
}

fn ftyp() -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(b"isom");
    payload.extend_from_slice(&0x200u32.to_be_bytes());
    for brand in [b"isom", b"iso2", b"avc1", b"mp41"] {
        payload.extend_from_slice(brand);
    }
    make_box(b"ftyp", &payload)
}

/// Copies a full box, replacing its duration field. Offsets count from the end of version and
/// flags, for version 0 and version 1 layouts.
fn with_duration(kind: &[u8; 4], payload: &[u8], offset_v0: usize, offset_v1: usize, duration: u64) -> io::Result<Vec<u8>> {
    let mut payload = payload.to_vec();
    let version = *payload.first().ok_or_else(|| invalid("empty box"))?;
    let (offset, bytes) = if version == 1 {
        (4 + offset_v1, duration.to_be_bytes().to_vec())
    } else {
        (4 + offset_v0, (duration.min(u64::from(u32::MAX)) as u32).to_be_bytes().to_vec())
    };
    payload
        .get_mut(offset..offset + bytes.len())
        .ok_or_else(|| invalid("box too short"))?
        .copy_from_slice(&bytes);
    Ok(make_box(kind, &payload))
}

fn to_timescale(duration: u64, from: u32, to: u32) -> u64 {
    (u128::from(duration) * u128::from(to) / u128::from(from)) as u64
}

fn rebuild_moov(
    moov: &[u8],
    movie: &Movie,
    tracks: &HashMap<u32, TrackSamples>,
    data_start: u64,
    wide: bool,
) -> io::Result<Vec<u8>> {
    let media_timescale: HashMap<u32, u32> = movie.tracks.iter().copied().collect();
    let movie_duration = |id: u32| {
        let track = &tracks[&id];
        to_timescale(track.duration(), media_timescale[&id], movie.timescale)
    };
    let longest = movie.tracks.iter().map(|&(id, _)| movie_duration(id)).max().unwrap_or(0);

    // Players play the enabled track of each kind and editors import every track, so only the
    // video and the first audio track, the mix when there is one, are enabled.
    let mut kinds_seen = Vec::new();
    let mut payload = Vec::new();
    for child in children(moov)? {
        match &child.kind {
            b"mvhd" => payload.extend(with_duration(b"mvhd", child.payload, 12, 20, longest)?),
            b"trak" => {
                let mut fields = Fields::new(find_child(child.payload, b"tkhd")?);
                let (version, _) = fields.full_header()?;
                fields.skip(if version == 1 { 16 } else { 8 })?;
                let id = fields.u32()?;

                let mut hdlr = Fields::new(find_child(find_child(child.payload, b"mdia")?, b"hdlr")?);
                hdlr.full_header()?;
                hdlr.skip(4)?;
                let kind = hdlr.kind()?;
                let enabled = !kinds_seen.contains(&kind);
                kinds_seen.push(kind);

                let trak = rebuild_trak(child.payload, &tracks[&id], movie_duration(id), enabled, data_start, wide)?;
                payload.extend(trak);
            }
            b"mvex" => {}
            _ => payload.extend_from_slice(child.whole),
        }
    }
    Ok(make_box(b"moov", &payload))
}

fn rebuild_trak(
    trak: &[u8],
    track: &TrackSamples,
    movie_duration: u64,
    enabled: bool,
    data_start: u64,
    wide: bool,
) -> io::Result<Vec<u8>> {
    let mut payload = Vec::new();
    for child in children(trak)? {
        match &child.kind {
            b"tkhd" => {
                let mut tkhd = child.payload.to_vec();
                let flags = if enabled { TRACK_ENABLED | TRACK_IN_MOVIE } else { TRACK_IN_MOVIE };
                tkhd.get_mut(1..4).ok_or_else(|| invalid("box too short"))?.copy_from_slice(&flags.to_be_bytes()[1..]);
                payload.extend(with_duration(b"tkhd", &tkhd, 16, 24, movie_duration)?);
            }
            b"mdia" => {
                let mut mdia = Vec::new();
                for part in children(child.payload)? {
                    match &part.kind {
                        b"mdhd" => mdia.extend(with_duration(b"mdhd", part.payload, 12, 20, track.duration())?),
                        b"minf" => {
                            let mut minf = Vec::new();
                            for item in children(part.payload)? {
                                if &item.kind == b"stbl" {
                                    minf.extend(rebuild_stbl(item.payload, track, data_start, wide)?);
                                } else {
                                    minf.extend_from_slice(item.whole);
                                }
                            }
                            mdia.extend(make_box(b"minf", &minf));
                        }
                        _ => mdia.extend_from_slice(part.whole),
                    }
                }
                payload.extend(make_box(b"mdia", &mdia));
            }
            _ => payload.extend_from_slice(child.whole),
        }
    }
    Ok(make_box(b"trak", &payload))
}

/// Run-length encodes consecutive equal values as (count, value).
fn runs<T: PartialEq + Copy>(values: impl IntoIterator<Item = T>) -> Vec<(u32, T)> {
    let mut encoded: Vec<(u32, T)> = Vec::new();
    for value in values {
        match encoded.last_mut() {
            Some((count, last)) if *last == value => *count += 1,
            _ => encoded.push((1, value)),
        }
    }
    encoded
}

fn rebuild_stbl(stbl: &[u8], track: &TrackSamples, data_start: u64, wide: bool) -> io::Result<Vec<u8>> {
    const INDEX: [&[u8; 4]; 7] = [b"stts", b"ctts", b"stss", b"stsz", b"stz2", b"stsc", b"stco"];
    let mut payload = Vec::new();
    for child in children(stbl)? {
        if !INDEX.contains(&&child.kind) && &child.kind != b"co64" {
            payload.extend_from_slice(child.whole);
        }
    }
    let samples = &track.samples;

    let durations = runs(samples.iter().map(|sample| sample.duration));
    let mut body = (durations.len() as u32).to_be_bytes().to_vec();
    for (count, duration) in durations {
        body.extend_from_slice(&count.to_be_bytes());
        body.extend_from_slice(&duration.to_be_bytes());
    }
    payload.extend(full_box(b"stts", 0, 0, &body));

    if samples.iter().any(|sample| sample.composition_offset != 0) {
        let offsets = runs(samples.iter().map(|sample| sample.composition_offset));
        let version = u8::from(offsets.iter().any(|&(_, offset)| offset < 0));
        let mut body = (offsets.len() as u32).to_be_bytes().to_vec();
        for (count, offset) in offsets {
            body.extend_from_slice(&count.to_be_bytes());
            body.extend_from_slice(&offset.to_be_bytes());
        }
        payload.extend(full_box(b"ctts", version, 0, &body));
    }

    if samples.iter().any(|sample| sample.flags & NON_SYNC_SAMPLE != 0) {
        let sync: Vec<u32> = (1..)
            .zip(samples)
            .filter(|(_, sample)| sample.flags & NON_SYNC_SAMPLE == 0)
            .map(|(number, _)| number)
            .collect();
        let mut body = (sync.len() as u32).to_be_bytes().to_vec();
        sync.iter().for_each(|number| body.extend_from_slice(&number.to_be_bytes()));
        payload.extend(full_box(b"stss", 0, 0, &body));
    }

    let mut body = Vec::new();
    match samples.first() {
        Some(first) if samples.iter().all(|sample| sample.size == first.size) => {
            body.extend_from_slice(&first.size.to_be_bytes());
            body.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        }
        _ => {
            body.extend_from_slice(&0u32.to_be_bytes());
            body.extend_from_slice(&(samples.len() as u32).to_be_bytes());
            samples.iter().for_each(|sample| body.extend_from_slice(&sample.size.to_be_bytes()));
        }
    }
    payload.extend(full_box(b"stsz", 0, 0, &body));

    let mut entries = Vec::new();
    for (index, chunk) in (1u32..).zip(&track.chunks) {
        if entries.last().is_none_or(|&(_, samples)| samples != chunk.samples) {
            entries.push((index, chunk.samples));
        }
    }
    let mut body = (entries.len() as u32).to_be_bytes().to_vec();
    for (first_chunk, samples) in entries {
        body.extend_from_slice(&first_chunk.to_be_bytes());
        body.extend_from_slice(&samples.to_be_bytes());
        body.extend_from_slice(&1u32.to_be_bytes());
    }
    payload.extend(full_box(b"stsc", 0, 0, &body));

    let mut body = (track.chunks.len() as u32).to_be_bytes().to_vec();
    for chunk in &track.chunks {
        let offset = data_start + chunk.offset;
        if wide {
            body.extend_from_slice(&offset.to_be_bytes());
        } else {
            body.extend_from_slice(&(offset as u32).to_be_bytes());
        }
    }
    payload.extend(full_box(if wide { b"co64" } else { b"stco" }, 0, 0, &body));

    Ok(make_box(b"stbl", &payload))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn runs_group_equal_neighbours() {
        assert_eq!(runs([5, 5, 7, 5]), vec![(2, 5), (1, 7), (1, 5)]);
        assert!(runs(Vec::<u32>::new()).is_empty());
    }

    #[test]
    fn truncated_box_is_ignored() {
        let mut file = io::Cursor::new([0, 0, 0, 100, b'm', b'd', b'a', b't', 0, 0].to_vec());
        assert!(read_header(&mut file, 0, 10).unwrap().is_none());
    }

    fn word_box(kind: &[u8; 4], flags: u32, words: &[u32]) -> Vec<u8> {
        let body: Vec<_> = words.iter().flat_map(|word| word.to_be_bytes()).collect();
        full_box(kind, 0, flags, &body)
    }

    fn track(id: u32, handler: &[u8; 4]) -> Vec<u8> {
        let mut trak = word_box(b"tkhd", 3, &[0, 0, id, 0, 0]);
        let mut mdia = word_box(b"mdhd", 0, &[0, 0, 1000, 0]);
        mdia.extend(word_box(b"hdlr", 0, &[0, u32::from_be_bytes(*handler)]));
        let stbl = make_box(b"stbl", &word_box(b"stsd", 0, &[0]));
        mdia.extend(make_box(b"minf", &stbl));
        trak.extend(make_box(b"mdia", &mdia));
        make_box(b"trak", &trak)
    }

    fn fragmented_movie() -> Vec<u8> {
        let mut moov = word_box(b"mvhd", 0, &[0, 0, 1000, 0]);
        moov.extend(track(1, b"vide"));
        moov.extend(track(2, b"soun"));
        moov.extend(track(3, b"soun"));

        let mut mvex = Vec::new();
        for (id, duration, size) in [(1, 33, 6), (2, 20, 4), (3, 20, 3)] {
            mvex.extend(word_box(b"trex", 0, &[id, 1, duration, size, 0]));
        }
        moov.extend(make_box(b"mvex", &mvex));
        make_box(b"moov", &moov)
    }

    fn fragment(sequence: u32, data: &[u8; 16]) -> Vec<u8> {
        let moof = |data_start: u32| {
            let mut body = word_box(b"mfhd", 0, &[sequence]);
            // The source outlasts the mix so sorting by duration would put it first.
            for (id, count, offset) in [(1, 1, 0), (2, 1, 6), (3, 2, 10)] {
                let mut traf = word_box(b"tfhd", 0x2_0000, &[id]);
                traf.extend(word_box(b"trun", 1, &[count, data_start + offset]));
                body.extend(make_box(b"traf", &traf));
            }
            make_box(b"moof", &body)
        };
        let data_start = moof(0).len() as u32 + 8;
        let mut bytes = moof(data_start);
        bytes.extend(make_box(b"mdat", data));
        bytes
    }

    fn recover(bytes: &[u8]) -> Result<Vec<u8>> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("hapiy-{}-{stamp}", std::process::id()));
        fs::create_dir(&dir)?;
        let source = dir.join("test.partial.mp4");
        let target = dir.join("test.mp4");
        let result = (|| {
            fs::write(&source, bytes)?;
            to_regular_mp4(&source, &target)?;
            Ok(fs::read(&target)?)
        })();
        fs::remove_dir_all(dir)?;
        result
    }

    #[test]
    fn recovered_recording_keeps_the_mix_as_first_audio_track() -> Result<()> {
        let mut input = ftyp();
        input.extend(fragmented_movie());
        input.extend(fragment(1, b"video1mix1s01s02"));
        input.extend(fragment(2, b"video2mix2s03s04"));
        input.extend(fragment(3, b"video3mix3s05s06"));
        input.truncate(input.len() - 4);

        let output = recover(&input)?;
        let boxes = children(&output)?;
        let kinds: Vec<_> = boxes.iter().map(|child| &child.kind).collect();
        assert_eq!(kinds, [b"ftyp", b"moov", b"mdat"]);
        assert_eq!(boxes[2].payload, b"video1mix1s01s02video2mix2s03s04");

        let moov = children(boxes[1].payload)?;
        assert!(!moov.iter().any(|child| &child.kind == b"mvex"));
        let tracks: Vec<_> = moov.iter().filter(|child| &child.kind == b"trak").collect();
        let expected = [
            (1, b"vide", true, 2, ["video1", "video2"]),
            (2, b"soun", true, 2, ["mix1", "mix2"]),
            (3, b"soun", false, 4, ["s01s02", "s03s04"]),
        ];
        assert_eq!(tracks.len(), expected.len());
        for (trak, (id, handler, enabled, count, chunks)) in tracks.iter().zip(expected) {
            let mut tkhd = Fields::new(find_child(trak.payload, b"tkhd")?);
            let (_, flags) = tkhd.full_header()?;
            tkhd.skip(8)?;
            assert_eq!(tkhd.u32()?, id);
            assert_eq!(flags & TRACK_ENABLED != 0, enabled, "track {id}");

            let mdia = find_child(trak.payload, b"mdia")?;
            let mut hdlr = Fields::new(find_child(mdia, b"hdlr")?);
            hdlr.skip(8)?;
            assert_eq!(&hdlr.kind()?, handler, "track {id}");

            let stbl = find_child(find_child(mdia, b"minf")?, b"stbl")?;
            let mut stsz = Fields::new(find_child(stbl, b"stsz")?);
            stsz.skip(8)?;
            assert_eq!(stsz.u32()?, count, "track {id}");
            let mut stco = Fields::new(find_child(stbl, b"stco")?);
            stco.full_header()?;
            assert_eq!(stco.u32()?, 2, "track {id}");
            for chunk in chunks {
                let offset = stco.u32()? as usize;
                assert_eq!(&output[offset..offset + chunk.len()], chunk.as_bytes(), "track {id}");
            }
        }
        Ok(())
    }
}
