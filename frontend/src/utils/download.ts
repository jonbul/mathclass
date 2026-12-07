/** Save a Blob as a file through a temporary `<a download>` (cycle 15, "Download my data"). CSP-safe. */
export function saveFile(blob: Blob, filename: string, doc: Document = document): void {
  const url = URL.createObjectURL(blob)
  const a = doc.createElement('a')
  a.href = url
  a.download = filename
  a.rel = 'noopener'
  a.hidden = true
  doc.body.appendChild(a)
  try {
    a.click()
  } finally {
    a.remove()
    // Give the browser a moment to start the download before freeing the URL.
    setTimeout(() => URL.revokeObjectURL(url), 10_000)
  }
}
