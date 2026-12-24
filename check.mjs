// Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
// Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
let tap=0, boxes=0, keyboard=0
const {instance}=await WebAssembly.instantiate(readFileSync('kevin.wasm'),{bboxy:{
  camera(){},look(){},key(code){return +(keyboard===code)},
  box_yaw(...args){assert(args.every(Number.isFinite));boxes++},
  input(p){
    const d=new DataView(game.memory.buffer,p,32)
    d.setFloat32(8,390,true)
    d.setFloat32(12,780,true)
    d.setFloat32(16,tap<0?60:330,true)
    d.setUint32(28,Number(tap!==0),true)
  }
}})
const game=instance.exports
// Finite model. One atomic exposure after up to two placements. The first
// lens samples the old placement. The door consumes only the final exposure.
const sides=[-1,1], shades=[-1,0,1]
let edges=0,broken=0
for(let hearts=0;hearts<4;hearts++)
for(const gull of sides) for(const old of shades) for(const now of shades){
  const actual=game.expose(gull,now)
  const expected=now===gull?hearts+1:0
  assert.equal(game.score(hearts,actual),expected)
  if(game.score(hearts,game.expose(gull,old))!==expected)broken++
  edges++
}
assert.equal(broken,32)
console.log(edges,'bounded transitions checked, early shutter rejected on',broken)
const state=new Int32Array(game.memory.buffer,game.state(),game.state_size()/4)
const initial=state.slice()
const side=2,shade=3,hearts=4,shot=5,early=8,room=9
function frame(action=0){
  boxes=0;tap=action;game.frame(0.05)
  assert(boxes>250)
}
function wait(n){while(n-->0)frame()}
function flash(){
  for(let n=0;n<42&&!state[shot];n++)frame()
  assert.notEqual(state[shot],0)
}
wait(55)
assert.equal(state[shot],0)
keyboard=256;frame();keyboard=0
assert.equal(state[shade],-1)
frame(1);flash()
assert.equal(state[shot],-1)
wait(60)
assert.equal(state[shot],-1)
frame(1)
assert.equal(state[room],1)
for(const target of sides){
  state.set(initial)
  if(target===1){frame(1);flash();wait(20);frame(1)}
  assert.equal(state[room],target)
  for(let n=1;n<=4;n++){
    if(n>1)wait(18)
    const camera=state[side]
    frame(-camera)
    wait(7)
    frame(camera)
    flash()
    assert.equal(state[early],-1)
    assert.equal(state[shot],1)
    assert.equal(state[hearts],n)
    assert.equal(state[room],target)
  }
  wait(30);frame(-1)
  assert.equal(state[room],-target)
  assert.equal(state[hearts],0)
}
state.set(initial)
frame(-1);flash();wait(18);frame(-1);flash()
assert.equal(state[shot],-1)
assert.equal(state[hearts],0)
// Cover before both shutters. Swap away after the amber exposure alone.
for (const last of [-1,1]) {
  state.set(initial)
  frame(-1);wait(7)
  assert.equal(state[early],1)
  frame(last);flash()
  assert.equal(state[early],1)
  assert.equal(state[shot],-last)
}
// Each new gull must re-arm. A late rescue loses the hypothetical early trip.
state.set(initial)
frame(-1);flash();wait(18)
assert.equal(state[early],0)
frame(-1);wait(7);frame(1);flash()
assert.equal(state[early],-1)
assert.equal(state[shot],1)
assert.equal(state[hearts],2)
assert.equal(game.score(1,state[early]),0)
console.log('WASM keyboard, touch coordinates, recovery, blocked leak, both rooms and replay passed')
