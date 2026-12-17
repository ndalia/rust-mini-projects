const table = document.querySelector('#board');
const form = document.querySelector('#puzzle');
const status = document.querySelector('#status');
const loadButton = document.querySelector('#load');
const solveButton = document.querySelector('#solve');
const clearButton = document.querySelector('#clear');
const cells = [];

const rows = table.createTBody();
for (let row = 0; row < 9; row++) {
  const line = rows.insertRow();
  for (let col = 0; col < 9; col++) {
    const input = document.createElement('input');
    input.inputMode = 'numeric';
    input.maxLength = 1;
    input.autocomplete = 'off';
    input.setAttribute('aria-label', `Row ${row + 1}, column ${col + 1}`);
    input.addEventListener('input', () => {
      for (const cell of cells.filter(cell => cell !== input && cell.classList.contains('solution'))) {
        cell.value = '';
        cell.className = '';
      }
      input.value = input.value.replace(/[^1-9]/g, '');
      input.className = input.value ? 'clue' : '';
      status.textContent = '';
    });
    input.addEventListener('keydown', event => {
      const directions = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] };
      if (!Object.hasOwn(directions, event.key)) return;
      event.preventDefault();
      const [dr, dc] = directions[event.key];
      if (row + dr >= 0 && row + dr < 9 && col + dc >= 0 && col + dc < 9) {
        cells[(row + dr) * 9 + col + dc].focus();
      }
    });
    line.insertCell().append(input);
    cells.push(input);
  }
}

function setBusy(busy) {
  loadButton.disabled = solveButton.disabled = clearButton.disabled = busy;
  for (const cell of cells) cell.readOnly = busy;
}

async function loadSample() {
  setBusy(true);
  try {
    const sample = document.querySelector('#sample').value;
    const response = await fetch(`./boards/board_${sample}.txt`);
    if (!response.ok) throw new Error('Sample unavailable');
    const lines = (await response.text()).split(/\r?\n/);
    cells.forEach((cell, i) => {
      const digit = lines[Math.floor(i / 9)]?.[i % 9];
      cell.value = digit && /[1-9]/.test(digit) ? digit : '';
      cell.className = cell.value ? 'clue' : '';
    });
    status.textContent = 'Sample loaded. Select Solve puzzle to fill the empty cells.';
  } catch {
    status.textContent = 'The sample could not load. You can still enter your own clues.';
  } finally {
    setBusy(false);
  }
}

loadButton.addEventListener('click', loadSample);
clearButton.addEventListener('click', () => {
  cells.forEach(cell => { cell.value = ''; cell.className = ''; });
  status.textContent = 'Board cleared.';
  cells[0].focus();
});
form.addEventListener('submit', event => {
  event.preventDefault();
  if (solveButton.disabled) return;
  const clues = Uint8Array.from(cells, cell => cell.classList.contains('solution') ? 0 : Number(cell.value));
  if (!clues.some(Boolean)) {
    status.textContent = 'Enter a clue or load a sample puzzle first.';
    return;
  }
  setBusy(true);
  status.textContent = 'Solving…';
  const worker = new Worker('./solver-worker.js');
  const timeout = setTimeout(() => finish('This puzzle took too long. Check the clues and try again.'), 7000);
  function finish(message) {
    clearTimeout(timeout);
    worker.terminate();
    setBusy(false);
    status.textContent = message;
  }
  worker.onmessage = ({ data }) => {
    if (data.code === 0) {
      cells.forEach((cell, i) => {
        cell.value = data.solution[i];
        cell.className = clues[i] ? 'clue' : 'solution';
      });
      finish('Solution found. Original clues are in bold.');
    } else {
      const messages = {
        1: 'Some clues conflict. Check each row, column, and 3 × 3 box.',
        2: 'No solution fits these clues.'
      };
      finish(messages[data.code] || 'The solver could not load. Reload the page and try again.');
    }
  };
  worker.onerror = () => finish('The solver could not start. Reload the page and try again.');
  worker.postMessage(clues);
});
loadSample();
