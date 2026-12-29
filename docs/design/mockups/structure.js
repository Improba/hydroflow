'use strict';

const select = document.querySelector('.bar select');
const notice = document.querySelector('aside');
const reference = document.querySelector('#reference');
const restore = document.createElement('button');
restore.textContent = 'Return to the reference view';
restore.onclick = () => {
  select.selectedIndex = 0;
  refresh();
  select.focus();
};

function refresh() {
  const state = select.selectedOptions[0];
  notice.hidden = !state.dataset.text;
  reference.hidden = !notice.hidden;
  if (!notice.hidden) {
    const title = document.createElement('h2');
    title.textContent = state.textContent;
    const message = document.createElement('p');
    message.textContent = state.dataset.text;
    notice.replaceChildren(title, message, restore);
  }
}

select.onchange = refresh;
refresh();

const choices = document.querySelectorAll('[data-view]');
function setView(view) {
  for (const button of choices) {
    button.setAttribute('aria-pressed', String(button.dataset.view === view));
  }
  document.querySelector('#projection').textContent = view === 'relief'
    ? 'Relief · Terrain view of a 2D run. No 3D calculation.'
    : 'Plan · Top-down view of a 2D run';
}

if (choices.length) {
  let initial = 'plan';
  try {
    if (sessionStorage.getItem('projection') === 'relief') initial = 'relief';
  } catch {
    // Browsers may restrict storage for locally opened files.
  }
  setView(initial);
  for (const button of choices) {
    button.onclick = () => {
      setView(button.dataset.view);
      try {
        sessionStorage.setItem('projection', button.dataset.view);
      } catch {
        // The current page still supports both views.
      }
    };
  }
}
