const solver = fetch('./demo.wasm').then(response => {
  if (!response.ok) throw new Error('Solver unavailable');
  return response.arrayBuffer();
}).then(bytes => WebAssembly.instantiate(bytes)).then(({ instance }) => instance.exports);

self.onmessage = async ({ data }) => {
  try {
    const wasm = await solver;
    const address = wasm.grid_pointer();
    new Uint8Array(wasm.memory.buffer, address, 81).set(data);
    const code = wasm.solve_grid();
    const solution = code === 0 ? new Uint8Array(wasm.memory.buffer, address, 81).slice() : null;
    self.postMessage({ code, solution });
  } catch {
    self.postMessage({ code: 3 });
  }
};
