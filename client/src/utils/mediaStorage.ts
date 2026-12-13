// Some native WebViews expose IndexedDB but cannot use Cache Storage for
// custom origins. Keep the original bytes under the same account-scoped key.
let opening: Promise<IDBDatabase> | undefined

function database() {
  return opening ??= new Promise<IDBDatabase>((resolve, reject) => {
    const request = indexedDB.open('paperphone-media', 1)
    request.onupgradeneeded = () => request.result.createObjectStore('files')
    request.onerror = () => reject(request.error)
    request.onsuccess = () => resolve(request.result)
  })
}

export async function readMedia(id: string): Promise<Blob | undefined> {
  const db = await database()
  return new Promise((resolve, reject) => {
    const request = db.transaction('files').objectStore('files').get(id)
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })
}

export async function storeMedia(entry: { id: string; blob: Blob } | null): Promise<void> {
  const db = await database()
  return new Promise((resolve, reject) => {
    const tx = db.transaction('files', 'readwrite')
    tx.oncomplete = () => resolve()
    tx.onabort = () => reject(tx.error)
    const files = tx.objectStore('files')
    if (entry) files.put(entry.blob, entry.id)
    else files.clear()
  })
}
