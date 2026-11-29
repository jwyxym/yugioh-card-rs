export function createRenderer() {
  const worker = new Worker(new URL('./render.worker.js', import.meta.url), { type: 'module' });
  const requests = new Map();
  let nextId = 0;
  let failure;
  const root = new URL(import.meta.env.BASE_URL, document.baseURI).href;

  function fail(error) {
    failure = error;
    for (const { reject } of requests.values()) reject(error);
    requests.clear();
  }

  worker.addEventListener('message', ({ data: { id, png, error } }) => {
    const request = requests.get(id);
    if (!request) return;
    requests.delete(id);
    if (error) request.reject(new Error(error));
    else request.resolve(new Blob([png], { type: 'image/png' }));
  });
  worker.addEventListener('error', (error) => fail(new Error(error.message || '渲染器启动失败')));
  worker.addEventListener('messageerror', () => fail(new Error('无法读取渲染结果')));

  return {
    render(kind, cardData, scale) {
      if (failure) return Promise.reject(failure);
      const data = { ...cardData, renderScale: scale };
      const artwork = data.artwork ? new URL(data.artwork, document.baseURI).href : '';
      delete data.artwork;
      return new Promise((resolve, reject) => {
        const id = ++nextId;
        requests.set(id, { resolve, reject });
        try {
          worker.postMessage({ id, kind, cardData: data, root, artwork });
        } catch (error) {
          requests.delete(id);
          reject(error);
        }
      });
    },
    close() {
      worker.terminate();
      fail(new Error('渲染器已关闭'));
    },
  };
}
