import { Capacitor, registerPlugin } from '@capacitor/core'
interface AttachmentSaverPlugin {
  begin(options: { fileName: string; mimeType: string }): Promise<{ id: string }>
  append(options: { id: string; data: string }): Promise<void>
  finish(options: { id: string }): Promise<void>
  abort(options: { id: string }): Promise<void>
}

const AttachmentSaver = registerPlugin<AttachmentSaverPlugin>('AttachmentSaver')
const NATIVE_SAVE_CHUNK_SIZE = 512 * 1024

export async function saveAttachmentBlob(blob: Blob, requestedName?: string, fileType?: string) {
  let nativeSaveId: string | undefined
  try {
    const fileName = (requestedName || 'attachment').replace(/[\\/:*?"<>|]/g, '_')

    // Android WebView does not reliably honor downloads whose source is a
    // blob: URL. Stream the authenticated response into a native temporary
    // file, then open Android's share/save chooser.
    if (Capacitor.getPlatform() === 'android' && Capacitor.isNativePlatform() && Capacitor.isPluginAvailable('AttachmentSaver')) {
      const started = await AttachmentSaver.begin({
        fileName,
        mimeType: fileType || blob.type || 'application/octet-stream',
      })
      nativeSaveId = started.id
      for (let offset = 0; offset < blob.size; offset += NATIVE_SAVE_CHUNK_SIZE) {
        const bytes = new Uint8Array(await blob.slice(offset, offset + NATIVE_SAVE_CHUNK_SIZE).arrayBuffer())
        let binary = ''
        for (let i = 0; i < bytes.length; i += 0x8000) {
          binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
        }
        await AttachmentSaver.append({ id: nativeSaveId, data: btoa(binary) })
      }
      await AttachmentSaver.finish({ id: nativeSaveId })
      nativeSaveId = undefined
      return
    }

    // Browser/PWA path.
    if (typeof File !== 'undefined' && navigator.share) {
      const file = new File([blob], fileName, { type: fileType || blob.type || 'application/octet-stream' })
      if (!navigator.canShare || navigator.canShare({ files: [file] })) {
        try {
          await navigator.share({ files: [file], title: fileName })
          return
        } catch (error) {
          if (error instanceof DOMException && error.name === 'AbortError') return
        }
      }
    }

    const objectUrl = URL.createObjectURL(blob)
    const anchor = document.createElement('a')
    anchor.href = objectUrl
    anchor.download = fileName
    anchor.style.display = 'none'
    document.body.appendChild(anchor)
    anchor.click()
    anchor.remove()
    window.setTimeout(() => URL.revokeObjectURL(objectUrl), 60_000)
  } catch (error) {
    if (nativeSaveId) void AttachmentSaver.abort({ id: nativeSaveId }).catch(() => undefined)
    throw error
  }
}
