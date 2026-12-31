// Company in a pond of this computer (tools/pond.sh): so many ducks that walk about, talk, draw at cheeks, want corn and leap over the rope.
//   node tools/pond_bots.mjs ROOM [HOW MANY=19] [walk|calm|rope|all] [ws://127.0.0.1:8790/gaga/pond/]
const [room, many = '19', what = 'all', base = 'ws://127.0.0.1:8790/gaga/pond/'] = process.argv.slice(2)
const any = n => Math.floor(Math.random() * n)
// Why they had to leave (docs/town/池塘.md).
const WHY = { 4000: 'talks rubbish', 4001: 'the pond is full', 4002: 'no water left today', 4003: 'dozed off', 4004: 'called twice', 4005: 'too old', 4006: 'talks too fast' }
let left = +many, told = 0, heard = 0
for (let i = 0; i < +many; i++) {
  const s = new WebSocket(base + room), say = (...m) => { if (s.readyState === 1) { told++; s.send(JSON.stringify(m)) } }
  let me = -1, all = new Set()
  s.onopen = () => say(1, 1, i % 7 === 6 ? 10 : 1, any(48), any(48), any(9), any(3), any(7), any(2 ** 31))
  s.onclose = e => {
    console.log(`${i} is out: ${WHY[e.code] ?? e.code}`)
    if (!--left) process.exit()
  }
  s.onmessage = ({ data }) => {
    heard++
    for (const m of JSON.parse(data)) {
      if (m[0] === 1) me = m[2]
      if (m[0] === 11) all.add(m[1])
      if (m[0] === 12) all.delete(m[1])
      if (m[0] === 7 && what === 'all' && any(3) === 0) setTimeout(say, any(1500), 8, m[1])
      if (m[0] === 9 && what !== 'walk' && m.length > 3 && m.length < 11 && !m.slice(3).includes(me) && any(3) === 0) setTimeout(say, any(2500), 9, 1)
    }
  }
  const lives = () => {
    if (s.readyState > 1) return
    const k = any(100)
    if (what === 'walk' || k < 45) say(2, 40 + any(920), 60 + any(740))
    else if (what === 'all' && k < 60) say(3, any(8))
    else if (what === 'all' && k < 75) say(4, any(8))
    else if (what === 'all' && k < 85 && all.size) {
      const who = [...all][any(all.size)], side = any(2)
      for (let j = 0; j < 6; j++) setTimeout(say, j * 160, 5, who, side, (side ? -8 : 8) * j, 3 * j)
      setTimeout(say, 1100, 6, who, side)
    } else if (what === 'all' && k < 88) say(7)
    else if (what === 'rope' || what === 'all' && k < 91) say(9, 1)
    setTimeout(lives, what === 'walk' ? 1500 + any(1500) : 2500 + any(6000))
  }
  setTimeout(lives, 500 + any(3000))
}
setInterval(() => { console.log(`told ${told}, heard ${heard}`); told = heard = 0 }, 10000)
