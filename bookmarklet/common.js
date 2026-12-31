function hondanaErrorText(error) {
  return error && error.message ? error.message : String(error);
}

function hondanaFetchOk(path) {
  return window.fetch(path).then((response) => {
    if (!response.ok) {
      throw new Error('HTTP ' + response.status);
    }
    return response;
  });
}

function hondanaBrowserEnv() {
  return {
    hostname: window.location.hostname,
    pathname: window.location.pathname,
    document: window.document,
    fetchJson: (path) => hondanaFetchOk(path).then((response) => response.json()),
    fetchPage: async (path) => {
      const response = await hondanaFetchOk(path);
      const html = await response.text();
      return {
        path: new URL(response.url, window.location.href).pathname,
        document: new window.DOMParser().parseFromString(html, 'text/html'),
      };
    },
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaBrowserEnv, hondanaErrorText };
}
