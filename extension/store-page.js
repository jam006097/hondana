async function hondanaReadList({ collect, now }) {
  try {
    const payload = await collect();
    if (payload.items.length === 0) {
      return { type: 'failed', reason: '本が見つかりませんでした' };
    }
    return { type: 'collected', text: JSON.stringify({ ...payload, collectedAt: now() }) };
  } catch (error) {
    return { type: 'failed', reason: error.message };
  }
}

async function hondanaCollectWhenAsked(page) {
  if (await page.send({ type: 'ready' })) {
    await page.send(await hondanaReadList(page));
  }
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaCollectWhenAsked };
} else {
  const collectStore = typeof hondanaCollectKindle === 'function' ? hondanaCollectKindle : hondanaCollectKobo;
  hondanaCollectWhenAsked({
    send: (message) => chrome.runtime.sendMessage(message),
    collect: () => collectStore(hondanaBrowserEnv()),
    now: () => Date.now(),
  });
}
