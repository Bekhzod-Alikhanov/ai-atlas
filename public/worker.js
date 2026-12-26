// Runs crates/worker beside the page. In: [country, state, engine, resilience]. Out: the same and the vertices.
const ready = fetch("worker.wasm")
  .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(new Error("worker.wasm " + r.status))))
  .then((bytes) => WebAssembly.instantiate(bytes))
  .then((m) => m.instance.exports);
onmessage = async ({ data }) => {
  try {
    const w = await ready;
    const at = w.build(...data);
    const out = new Uint8Array(w.memory.buffer, at, w.len()).slice().buffer;
    postMessage([...data, out], [out]);
  } catch (e) {
    postMessage(null);
  }
};
