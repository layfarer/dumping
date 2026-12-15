// Small progressive-enhancement helpers around htmx. No inline scripts are used,
// so the strict Content-Security-Policy (script-src 'self') keeps working.

// Only the parts of the htmx event payload that this script reads.
interface HtmxEventDetail {
  xhr: XMLHttpRequest;
  shouldSwap: boolean;
  isError: boolean;
  successful?: boolean;
}

// Register htmx events so addEventListener infers the correct event type.
interface HTMLElementEventMap {
  'htmx:beforeSwap': CustomEvent<HtmxEventDetail>;
  'htmx:responseError': CustomEvent<HtmxEventDetail>;
  'htmx:sendError': CustomEvent<HtmxEventDetail>;
  'htmx:afterRequest': CustomEvent<HtmxEventDetail>;
}

(() => {
  const toast = document.getElementById('toast');
  let timer: number | undefined;
  const showToast = (message: string): void => {
    if (!toast) return;
    toast.textContent = message;
    toast.hidden = false;
    window.clearTimeout(timer);
    timer = window.setTimeout(() => { toast.hidden = true; }, 4000);
  };

  // The server answers form validation problems with 422 and an HTML fragment.
  // htmx ignores 4xx/5xx by default, so opt in to swapping those fragments.
  document.body.addEventListener('htmx:beforeSwap', (event) => {
    if (event.detail.xhr.status === 422) {
      event.detail.shouldSwap = true;
      event.detail.isError = false;
    }
  });

  document.body.addEventListener('htmx:responseError', (event) => {
    const { xhr } = event.detail;
    if (xhr.status === 429) {
      const wait = xhr.getResponseHeader('Retry-After');
      showToast(`Too many requests. Try again in ${wait || 'a few'} seconds.`);
    } else if (xhr.status === 404) {
      showToast('That item no longer exists.');
    } else {
      showToast(`Request failed (${xhr.status}).`);
    }
  });
  document.body.addEventListener('htmx:sendError', () => showToast('Network error. Please try again.'));

  // After a successful "create link" request: clear the form and any old error.
  document.body.addEventListener('htmx:afterRequest', (event) => {
    const form = event.target;
    if (
      event.detail.successful &&
      form instanceof HTMLFormElement &&
      form.matches('form[data-reset-on-success]')
    ) {
      form.reset();
      document.getElementById('create-error')?.replaceChildren();
    }
  });

  // "Copy" buttons.
  document.body.addEventListener('click', (event) => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest<HTMLElement>('[data-copy]');
    const text = button?.dataset.copy;
    if (!button || text === undefined || !navigator.clipboard) return;
    void navigator.clipboard.writeText(text).then(() => {
      const label = button.textContent;
      button.textContent = 'Copied!';
      window.setTimeout(() => { button.textContent = label; }, 1200);
    });
  });
})();
