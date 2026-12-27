import {test} from 'node:test'
import assert from 'node:assert/strict'
import {rgb,hex,hsv,hsl,split,shade,valid} from '../src/color.ts'
test('round trip RGB, HSV and HSL',()=>{
  for(let i=0;i<10000;i++){
    const c=hex([i%256,i*13%256,i*37%256])
    const {h,s,v,sl,l}=split(c)
    assert.equal(hsv(h,s,v),c)
    assert.equal(hsl(h,sl,l),c)
    assert.equal(hex(rgb(c)),c)
  }
})
test('color limits',()=>{
  assert.equal(shade('#f4a1f2',-100),'#000000')
  assert.equal(shade('#f4a1f2',100),'#FFFFFF')
  assert.equal(valid('#999'),false)
  assert.equal(valid('#ffffff'),true)
})
