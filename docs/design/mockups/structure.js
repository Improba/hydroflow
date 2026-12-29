'use strict';

const select = document.querySelector('select');
const notice = document.querySelector('aside');
const reference = document.querySelector('#reference');
const restore = document.createElement('button');
restore.textContent = 'Retrouver la vue de référence';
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
