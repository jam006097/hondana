interface Seen {
  drawn: number;
  text: number;
}

const LARGE = 40000;

function isLarge(width: number, height: number): boolean {
  return width * height >= LARGE;
}

function insideOf(frame: HTMLIFrameElement): Seen[] {
  try {
    return frame.contentDocument ? [look(frame.contentDocument)] : [];
  } catch {
    return [];
  }
}

function drawnOn(page: Document): number {
  const canvases = [...page.querySelectorAll('canvas')];
  const images = [...page.querySelectorAll('img')];
  return (
    canvases.filter((canvas) => isLarge(canvas.width, canvas.height)).length +
    images.filter((i) => isLarge(i.naturalWidth, i.naturalHeight)).length +
    page.querySelectorAll('svg image').length
  );
}

function look(page: Document): Seen {
  const frames = [...page.querySelectorAll('iframe')].flatMap(insideOf);
  const own = {
    drawn: drawnOn(page),
    text: page.querySelector('body')?.textContent.trim().length ?? 0,
  };
  return frames.reduce(
    (sum, frame) => ({
      drawn: sum.drawn + frame.drawn,
      text: sum.text + frame.text,
    }),
    own,
  );
}

export function readerLook(page: Document, place: Location): string {
  return JSON.stringify({
    origin: place.origin,
    path: `/${place.pathname.split('/')[1] ?? ''}`,
    ready: page.readyState,
    ...look(page),
  });
}
