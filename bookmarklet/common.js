function hondanaErrorText(error) {
  return error && error.message ? error.message : String(error);
}

function hondanaBrowserEnv() {
  return {
    hostname: window.location.hostname,
    pathname: window.location.pathname,
    document: window.document,
    fetchJson: (path) =>
      window.fetch(path).then((response) => {
        if (!response.ok) {
          throw new Error('HTTP ' + response.status);
        }
        return response.json();
      }),
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaBrowserEnv, hondanaErrorText };
}
