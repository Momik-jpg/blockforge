import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import vm from 'node:vm';

const source = readFileSync(process.argv[2] ?? new URL('../src/viewer.html', import.meta.url), 'utf8');
const script = source.match(/<script>([\s\S]*?)<\/script>/)[1];
const cube = { from:[0,0,0], size:[16,2,2], inflate:0, pivot:[0,0,0], rotation:[0,0,0] };
const arm = { name:'arm', pivot:[0,0,0], rotation:[0,0,0], cubes:[cube] };
const wave = { name:'wave', loop:'loop', length:1, tracks:[
  { bone:'arm', channel:'rotation', keys:[0,90,0].map((z,i)=>({t:i/2,v:[0,0,z],ease:'linear'})) },
] };

function viewer(bones, animations=[], width=360, height=320) {
  const raf = [], nodes = new Map(), views = ['front','side','iso'].map(view => ({ dataset:{view} }));
  const ctx = { setTransform(){}, clearRect(){}, getImageData(x,y,w,h){return {data:new Uint8ClampedArray(w*h*4)};}, putImageData(){} };
  const canvas = { clientWidth:width, clientHeight:height, getContext:()=>ctx, setPointerCapture(){} };
  nodes.set('#c',canvas);
  const node = key => { if (!nodes.has(key)) nodes.set(key,{value:key==='#speed'?'1':''}); return nodes.get(key); };
  const context = vm.createContext({
    document:{querySelector:node,querySelectorAll:()=>views}, window:{devicePixelRatio:1},
    matchMedia:()=>({matches:true}), performance:{now:()=>0}, requestAnimationFrame:cb=>raf.push(cb),
  });
  const data = { name:'fixture', bones, animations, diags:[] };
  // Load the real self-contained viewer, capturing the projection used by draw().
  const instrumented = script.replace('/*BF_DATA*/null',JSON.stringify(data))
    .replace('  const light = norm([0.35,1,-0.6]);','  globalThis.probe = { project, pose };\n  const light = norm([0.35,1,-0.6]);');
  vm.runInContext(instrumented + '\nglobalThis.corners=(pose)=>{const mats=boneMatrices(pose); return data.bones.flatMap(b=>b.cubes.flatMap(c=>cubeCorners(c,mats[b.name])));};',context);
  if (vm.runInContext("typeof poseAtTime === 'function'", context)) {
    vm.runInContext('globalThis.fitCalls=0; const actualPoseAtTime=poseAtTime; poseAtTime=(...args)=>{globalThis.fitCalls++; return actualPoseAtTime(...args);};', context);
  }
  let now = 0;
  return {
    frame(){
      const cb = raf.shift(); assert.ok(cb); cb(++now);
      const { project, pose } = context.probe;
      return {corners:context.corners(pose).map(project),reference:Array.from(project([16,0,0]))};
    },
    node, canvas, fitCalls:()=>context.fitCalls, view:key=>views.find(b=>b.dataset.view===key).onclick(),
  };
}

function inside(frame,w,h,label){
  assert.ok(frame.corners.length);
  for(const [x,y] of frame.corners) assert.ok(x>=0&&x<=w&&y>=0&&y<=h,label+': corner outside viewport: '+[x,y]);
}

test('mobile view includes static cube rotation and inflate', () => {
  const v = viewer([{...arm,cubes:[{...cube,rotation:[0,0,90],inflate:2}]}]);
  for(const view of ['front','side','iso']){ v.view(view); inside(v.frame(),360,320,view); }
});

test('framing stays stable across a clip, pause and resize, while manual zoom still works', () => {
  const v=viewer([arm],[wave]);
  v.view('front');
  let ref,y0;
  for (const value of [0,125,250,375,500,625,750,875,999]){
    v.node('#scrub').oninput({target:{value}});
    const f=v.frame();
    inside(f,360,320,'t='+value);
    if (!value) {ref=f.reference;y0=f.corners[1][1];}
    assert.deepEqual(f.reference,ref);
    if (value===500) assert.notEqual(f.corners[1][1],y0);
  }
  v.node('#play').onclick();
  inside(v.frame(),360,320,'resume');
  v.canvas.clientHeight=230;
  const resize=v.frame();
  inside(resize,360,230,'resize');
  v.canvas.onwheel({deltaY:-1,preventDefault(){}});
  assert.notDeepEqual(v.frame().reference,resize.reference);
});

test('parent transform and a one-millisecond translation key stay visible', () => {
  const base={name:'base',pivot:[0,0,0],rotation:[0,0,90],cubes:[]};
  const dash={name:'dash',loop:'once',length:1,tracks:[{
    bone:'arm',channel:'position',keys:[{t:0.5,v:[0,0,0],ease:'linear'},{t:0.501,v:[65,0,0],ease:'linear'},{t:0.502,v:[0,0,0],ease:'linear'}],
  }]};
  const v=viewer([base,{...arm,parent:'base'}],[dash],180,320);
  v.view('front');
  v.node('#scrub').oninput({target:{value:501}});
  inside(v.frame(),180,320,'short key');
});


test('dense clips have a fixed fitting budget and scrubbing does not re-fit', () => {
  const bones=Array.from({length:24},(_,i)=>({...arm,name:'arm'+i}));
  const dense={name:'dense',loop:'loop',length:3,tracks:bones.map((bone,b)=>({
    bone:bone.name,channel:'rotation',
    keys:Array.from({length:60},(_,i)=>({t:i/20+b/10000,v:[0,0,i%2?60:-60],ease:'linear'})),
  }))};
  const v=viewer(bones,[dense],230,320);
  v.frame();
  const calls=v.fitCalls();
  assert.ok(calls>1 && calls<=97,'actual pose evaluations: '+calls);
  v.node('#scrub').oninput({target:{value:500}});
  v.frame();
  assert.equal(v.fitCalls(),calls+1);
});


test('a brief elastic movement samples its first overshoot', () => {
  const elastic={name:'elastic',loop:'once',length:1,tracks:[{
    bone:'arm',channel:'position',keys:[
      {t:.105,v:[0,0,0],ease:'linear'},{t:.120,v:[80,0,0],ease:'easeOutElastic'},
      {t:.122,v:[0,0,0],ease:'linear'},
    ],
  }]};
  const v=viewer([arm],[elastic],360,720);
  v.view('front');
  v.node('#scrub').oninput({target:{value:107}});
  inside(v.frame(),360,720,'elastic overshoot');
});

test('scrubbing a loop to 100% holds its final step key until playback resumes', () => {
  const clip = { ...wave, tracks:[{bone:'arm',channel:'position',keys:[
    {t:0,v:[0,0,0],ease:'linear'}, {t:1,v:[16,0,0],ease:'step'},
  ]}] };
  const v = viewer([arm],[clip]);
  v.view('front');
  const slider = v.node('#scrub'), play = v.node('#play');
  slider.oninput({target:{value:'0'}});
  const start = v.frame().corners[0][0];
  slider.oninput({target:{value:'1000'}});
  for (let i=0; i<2; i++) {
    assert.notEqual(v.frame().corners[0][0],start);
    assert.equal(+slider.value,1000);
    assert.equal(v.node('#time').textContent,'1.00 s / 1 s');
  }
  play.onclick();
  assert.equal(v.frame().corners[0][0],start);
  assert.equal(+slider.value,1);
  slider.oninput({target:{value:'999'}});
  play.onclick();
  assert.equal(v.frame().corners[0][0],start);
  assert.equal(+slider.value,0);
});

test('one-shot and hold stop at the end and restart on a single click', () => {
  for (const loop of ['once','hold']) {
    const v = viewer([arm],[{...wave,loop}]);
    v.node('#scrub').oninput({target:{value:'999'}});
    const play = v.node('#play');
    play.onclick();
    v.frame();
    assert.equal(+v.node('#scrub').value,1000);
    assert.equal(play.textContent,'▶ Abspielen');
    play.onclick();
    v.frame();
    assert.equal(+v.node('#scrub').value,1);
    assert.equal(play.textContent,'⏸ Pause');
  }
});
