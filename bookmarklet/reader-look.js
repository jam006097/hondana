(() => {
  const LARGE = 40000;
  const isLarge = (width, height) => width * height >= LARGE;
  const look = (page) => {
    const frames = [...page.querySelectorAll('iframe')].flatMap((frame) => {
      try {
        return frame.contentDocument ? [look(frame.contentDocument)] : [];
      } catch {
        return [];
      }
    });
    const drawn =
      [...page.querySelectorAll('canvas')].filter((canvas) => isLarge(canvas.width, canvas.height)).length +
      [...page.querySelectorAll('img')].filter((image) => isLarge(image.naturalWidth, image.naturalHeight)).length +
      [...page.querySelectorAll('svg image')].length;
    const text = page.body ? page.body.textContent.trim().length : 0;
    return frames.reduce((sum, frame) => ({ drawn: sum.drawn + frame.drawn, text: sum.text + frame.text }), { drawn, text });
  };
  return JSON.stringify({ origin: location.origin, path: `/${location.pathname.split('/')[1]}`, ready: document.readyState, ...look(document) });
})()
