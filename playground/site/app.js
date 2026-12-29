'use strict';
const byId = id => document.getElementById(id);
const code=byId('code'), output=byId('output'), state=byId('state');
const run=byId('run'), lesson=byId('lesson');
let moduleReady, examples, active, timer, current;
function stop() {
  clearTimeout(timer);
  active?.terminate();
  active=null;
}
function finish(result) {
  stop();
  output.textContent=result;
  state.textContent=/J\d{4}/.test(result)?'وګوره':'بشپړ شو';
}
function execute() {
  stop();
  const bytes=new TextEncoder().encode(code.value);
  if (bytes.length>65536) return finish('J6501 — 64 KiB');
  state.textContent='چلېږي…';
  output.textContent='';
  const worker=active=new Worker('worker.js');
  timer=setTimeout(()=>finish('J6501 — وخت ختم شو'),3000);
  worker.onmessage=e=>{if(worker===active) finish(e.data)};
  worker.onerror=()=>{if(worker===active) finish('J6501 — د تمرين حد ختم شو')};
  worker.postMessage({module:moduleReady,bytes});
}
run.onclick=execute;
code.onkeydown=e=>{
  if ((e.ctrlKey || e.metaKey) && e.key==='Enter' && !run.disabled) {
    e.preventDefault();
    execute();
  }
};
code.oninput=()=>{stop();state.textContent='بدل شو'};
byId('clear').onclick=()=>{stop();state.textContent='';output.textContent=''};
byId('download').onclick=()=>{
  const url=URL.createObjectURL(new Blob([code.value],{type:'text/plain;charset=utf-8'}));
  const a=document.createElement('a');
  a.href=url; a.download='lesson.jaba'; a.click();
  setTimeout(()=>URL.revokeObjectURL(url),10000);
};
lesson.onchange=()=>{
  if(current && examples[current]!==code.value && !confirm('کوډ بدل شوے دے. بل مثال پرانيزم؟')){
    lesson.value=current;
    return;
  }
  current=lesson.value;
  code.value=examples[current];
  execute();
};
async function init(){
  run.disabled=lesson.disabled=code.disabled=true;
  try{
    [moduleReady,examples]=await Promise.all([
      fetch('jaba.wasm').then(r=>r.arrayBuffer()).then(b=>WebAssembly.compile(b)),
      fetch('examples.json').then(r=>r.json())
    ]);
    run.disabled=lesson.disabled=code.disabled=false;
    lesson.onchange();
  }catch{finish('د ژبې فايلونه بيا پرانيزه')}
}
init();
