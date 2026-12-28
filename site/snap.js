// The duck's picture for people to send: onto the clipboard, or where a page may not do that, into the downloads.

/// `png`: the file. Has to be called while a click is being handled: browsers ask for that.
/// Returns 0 if it lies on the clipboard, 1 if it became a file, 2 if neither was allowed.
export async function snap(png) {
  const picture = new Blob([png], { type: 'image/png' })
  try {
    await navigator.clipboard.write([new ClipboardItem({ [picture.type]: picture })])
    return 0
  } catch { /* no permission, or no clipboard for pictures in this browser */ }
  try {
    const link = document.createElement('a')
    link.href = URL.createObjectURL(picture)
    link.download = 'GAGA.png'
    link.click()
    setTimeout(() => URL.revokeObjectURL(link.href), 60000)
    return 1
  } catch {
    return 2
  }
}
