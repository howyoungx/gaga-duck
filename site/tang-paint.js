// Draws ducks of the pond beside the page (tang.js), which then only has our own to draw. This worker has a program of its own (gaga.wasm)
// that hears what the page hears; where everybody is on the page, and what is to be heard, is the page's business. What it is sent:
//
//   { code, part, of }     first of all: the compiled program, and which share of them it draws (Tang::shares in core/src/town/tang/)
//   { view }               how large
//   { hear }               a message of the server
//   { now, secs }          a moment: back come all pictures there is time for, { view, all: [{ k, wide, high, px }] }, maybe none

let w = null, waiting = [], view = null
/// So many milliseconds it may draw at a stretch: then somebody may have something new to say.
const TIME = 12

const does = data => {
  if (data.view) w.tang_view(...view = data.view)
  else if (data.hear) {
    const m = data.hear, at = w.tang_room(m.length)
    new Float64Array(w.memory.buffer, at, m.length).set(m)
    w.tang_hears()
  } else {
    const began = performance.now(), all = []
    w.tang_tick(data.now, data.secs)
    while (w.tang_tells()) { /* that is said by the page */ }
    for (let at; performance.now() - began < TIME && (at = w.tang_draw());) {
      const [k, wide, high, from] = new Int32Array(w.memory.buffer, at, 4)
      all.push({ k, wide, high, px: w.memory.buffer.slice(from >>> 0, (from >>> 0) + wide * high * 4) })
    }
    postMessage({ view, all }, all.map(p => p.px))
  }
}
onmessage = async ({ data }) => {
  if (data.code) {
    const { exports } = await WebAssembly.instantiate(data.code, {})
    exports.letter(0)
    exports.tang_open(data.part)
    exports.tang_shares(data.part, data.of)
    w = exports
    waiting.splice(0).forEach(does)
  } else if (w) does(data)
  else waiting.push(data)
}
