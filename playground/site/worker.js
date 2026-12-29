// One worker per run. The supplied module has no host imports.
onmessage = async ({data:{module,bytes}}) => {
  try {
    const {exports:e}=new WebAssembly.Instance(module,{});
    new Uint8Array(e.memory.buffer,e.input(),bytes.length).set(bytes);
    const answer=e.run(bytes.length);
    if(answer===0n) throw Error();
    const out=new Uint8Array(e.memory.buffer,Number(answer & 0xffffffffn),Number(answer >> 32n));
    postMessage(new TextDecoder().decode(out));
  } catch {
    postMessage('J6501 — د تمرين حد ختم شو');
  }
};
