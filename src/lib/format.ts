const pad = (value: number) => String(value).padStart(2, "0");

export function formatDuration(totalSeconds: number) {
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor(totalSeconds / 60) % 60;
  return `${pad(hours)}:${pad(minutes)}:${pad(totalSeconds % 60)}`;
}

export function formatResolution(width: number, height: number) {
  return `${width} × ${height}`;
}

/** Shows paths under the user's Videos folder the way File Explorer names them. */
export function displayFolder(path: string, videosFolder: string | null) {
  if (videosFolder && path.toLowerCase().startsWith(videosFolder.toLowerCase())) {
    return `Videos${path.slice(videosFolder.length)}`;
  }
  return path;
}
