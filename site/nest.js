// The heavy work, beside the page: building the duck takes some tenths of a second, and a page that does this itself
// stands still meanwhile; even one sound takes longer than there is time for in the moment when somebody lets go of a
// cheek. So this worker has programs (gaga.wasm) of its own. What it is sent, and what it sends back:
//
//   { code }                 first of all: the compiled program
//   { clock, kept, seed }    { memory }: a duck. At rest, its memory is all there is to a program.
//   { sound, take, shape }   the same with `samples` and their `rate`: a sound
//   { throat }               nothing: from now on it speaks with that voice

let code, voice

onmessage = async ({ data }) => {
  if (data.code) {
    code = data.code
    voice = WebAssembly.instantiate(code, {})
  } else if (data.clock) {
    const { exports: w } = await WebAssembly.instantiate(code, {})
    w.clock(...data.clock)
    const b = new TextEncoder().encode(data.kept), at = w.letter(b.length)
    new Uint8Array(w.memory.buffer, at, b.length).set(b)
    w.start(data.seed)
    const memory = w.memory.buffer.slice(0)
    postMessage({ memory }, [memory])
  } else if ('throat' in data) {
    (await voice).exports.voice(data.throat)
  } else {
    const { exports: w } = await voice
    // The call comes first: it may move the memory.
    const at = w.wave(data.sound, data.take, ...data.shape)
    const [from, length] = new Uint32Array(w.memory.buffer, at, 2)
    const samples = new Float32Array(w.memory.buffer, from, length).slice()
    postMessage({ ...data, samples, rate: w.rate() }, [samples.buffer])
  }
}
