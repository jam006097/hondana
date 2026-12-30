function hondanaStoreOf(link) {
  return link.href.includes('hondanaRunKindle(') ? 'kindle' : 'kobo';
}

function hondanaShowStatus(document, text) {
  let status = document.querySelector('.hondana-extension-status');
  if (!status) {
    status = document.createElement('p');
    status.className = 'hondana-extension-status';
    status.setAttribute('role', 'status');
    document.querySelector('.panel h2').after(status);
  }
  status.textContent = text;
}

function hondanaConnectApp({ window, send, isUserClick }) {
  const { document } = window;
  document.documentElement.setAttribute('data-hondana-extension', '');
  document.addEventListener(
    'click',
    (event) => {
      const link = event.target.closest('a.bookmarklet');
      if (!link || !isUserClick(event)) {
        return;
      }
      event.preventDefault();
      send({ type: 'start', store: hondanaStoreOf(link) });
      hondanaShowStatus(document, '開いたタブでログインすると、自動で取り込みます');
    },
    true,
  );
  return (message) => {
    if (message.type === 'deliver') {
      hondanaShowStatus(document, '');
      window.dispatchEvent(new window.MessageEvent('message', { origin: message.origin, data: message.text }));
    }
    if (message.type === 'failed') {
      hondanaShowStatus(document, '取り込めませんでした: ' + message.reason);
    }
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaConnectApp };
} else {
  chrome.runtime.onMessage.addListener(
    hondanaConnectApp({
      window,
      send: (message) => chrome.runtime.sendMessage(message),
      isUserClick: (event) => event.isTrusted,
    }),
  );
}
