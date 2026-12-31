// One isolated instance per request. The engine has no host imports.
onmessage = ({ data: { module, bytes } }) => {
  try {
    const { exports: e } = new WebAssembly.Instance(module, {});
    if (!(bytes instanceof Uint8Array) || bytes.length > e.input_capacity())
      throw Error();
    new Uint8Array(e.memory.buffer, e.input(), bytes.length).set(bytes);
    const answer = e.run(bytes.length);
    if (!answer) throw Error();
    const out = new Uint8Array(
      e.memory.buffer,
      Number(answer & 0xffffffffn),
      Number(answer >> 32n),
    );
    postMessage(JSON.parse(new TextDecoder().decode(out)));
  } catch {
    postMessage({
      error:
        "J6501 — د تمرين حد ختم شو · Worker stopped. Try a smaller program.",
    });
  }
};
