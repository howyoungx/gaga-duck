// The pond's server, tried for real: starts it on this computer (wrangler dev, nothing is signed in, nothing goes out) and calls it from
// Node's own WebSockets. Takes about a minute.   node tools/pond_test.mjs   (WRANGLER: the wrangler.js to take, if not the newest that npx has)
// The clock of the server can be put forward here, and one can look inside: that is added below, in a file of its own that never goes online.
import { spawn } from 'node:child_process'
import { globSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const PORT = +(process.env.PORT ?? 8870), pond = fileURLToPath(new URL('../pond/', import.meta.url)), box = mkdtempSync(join(tmpdir(), 'pond-'))
const version = f => JSON.parse(readFileSync(join(f, '../../package.json'))).version.split('.').map(Number)
const wrangler = process.env.WRANGLER ?? globSync(join(homedir(), '.npm/_npx/*/node_modules/wrangler/bin/wrangler.js'))
  .sort((a, b) => version(b)[0] - version(a)[0] || version(b)[1] - version(a)[1])[0]
writeFileSync(join(box, 'entry.js'), `
import real, { Meter as M, Pond as P } from ${JSON.stringify(join(pond, 'worker.js'))}
const now = Date.now.bind(Date)
let ahead = 0, births = 0, deaf = false
Date.now = () => now() + ahead
export class Meter extends M {
  add(...a) { if (deaf) throw new Error('deaf'); return super.add(...a) }
  sheet(set) { if (set) this.ctx.storage.kv.put('day', { day: Math.floor(Date.now() / 864e5), ...set }); return this.ctx.storage.kv.get('day') }
}
export class Pond extends P {
  constructor(...a) { super(...a); births++ }
  async fetch(url, ...a) {
    if (!String(url.url ?? url).startsWith('http://look')) return super.fetch(url, ...a)
    return Response.json({ births, room: this.room, hands: this.hands.size, lines: this.lines().length, kept: [...await this.ctx.storage.list()].length })
  }
}
export default { async fetch(request, env) {
  const u = new URL(request.url), q = u.searchParams
  if (q.has('ahead')) { ahead += +q.get('ahead'); return Response.json(Date.now()) }
  if (q.has('deaf')) { deaf = q.get('deaf') === '1'; return Response.json(deaf) }
  if (q.has('meter')) return Response.json(await env.METER.get(env.METER.idFromName('meter')).sheet(JSON.parse(q.get('meter'))) ?? null)
  if (q.has('look')) return env.POND.get(env.POND.idFromName(q.get('look'))).fetch('http://look')
  return real.fetch(request, env)
} }`)
writeFileSync(join(box, 'wrangler.json'), JSON.stringify({ ...JSON.parse(readFileSync(join(pond, 'wrangler.jsonc'), 'utf8').replace(/^\s*\/\/.*$/gm, '')), main: 'entry.js' }))
const serve = (port, ...more) => spawn(process.execPath, [wrangler, 'dev', '-c', join(box, 'wrangler.json'), '--local', '--ip', '127.0.0.1', '--port', port, '--inspector-port', port + 1,
  '--persist-to', join(box, `kept${port}`), '--log-level', 'warn', ...more], { stdio: ['ignore', 'inherit', 'inherit'], env: { ...process.env, CI: '1', WRANGLER_SEND_METRICS: 'false', WRANGLER_HIDE_BANNER: 'true', WRANGLER_LOG_PATH: join(box, 'log') } })
const servers = [serve(PORT, '--var', 'OPEN:1'), serve(PORT + 2)]

const wait = ms => new Promise(r => setTimeout(r, ms))
const ask = async (what, port = PORT) => (await fetch(`http://127.0.0.1:${port}/${what}`)).json()
const look = room => ask(`?look=${room}`), ahead = ms => ask(`?ahead=${ms}`), meter = set => ask(`?meter=${encodeURIComponent(JSON.stringify(set ?? null))}`)
let rooms = 0, passes = 1000, good = 0, bad = 0
const room = () => `ppppp${[...String(++rooms).padStart(3, '0')].map(c => 'abcdefghjk'[c]).join('')}`
const is = (ok, what) => { ok ? good++ : bad++; console.log(`${ok ? '  ok ' : 'NOT  '} ${what}`) }
class Duck {
  all = []
  constructor(at, { pass = passes++, silent = false } = {}) {
    this.line = new WebSocket(`ws://127.0.0.1:${PORT}/gaga/pond/${at}`)
    this.open = new Promise(r => { this.line.onopen = () => { if (!silent) this.say(1, 1, 1, 5, 7, 0, 2, 3, pass); r() } })
    this.out = new Promise(r => { this.line.onclose = e => { this.code = e.code; r(e.code) } })
    this.line.onmessage = ({ data }) => { for (const m of JSON.parse(data)) { this.all.push(m); if (m[0] === 1) this.me = m[2] } }
  }
  say(...m) { this.raw(JSON.stringify(m)) }
  raw(text) { if (this.line.readyState === 1) this.line.send(text) }
  of(kind) { return this.all.filter(m => m[0] === kind) }
  async in() { for (let i = 0; i < 60 && this.me === undefined && !this.code; i++) await wait(50); return this }
}
const flock = async (at, n) => { const all = []; for (let i = 0; i < n; i++) all.push(await new Duck(at).in()); return all }
const away = async all => { all.forEach(d => d.line.close()); await Promise.all(all.map(d => d.out)); await wait(200) }
const code = d => Promise.race([d.out, wait(4000).then(() => 'still there')])
const same = lists => lists.every(l => JSON.stringify(l) === JSON.stringify(lists[0]))

try {
  for (const port of [PORT, PORT + 2]) for (let i = 0; ; i++) try { await ask('?ahead=0', port); break } catch { if (i > 150) throw new Error('the server does not start'); await wait(200) }

  console.log('at the door')
  const knock = (port, path, headers = {}) => new Promise(r => import('node:http').then(({ get }) => {
    const q = get({ port, host: '127.0.0.1', path, headers: { ...headers.plain ? {} : { Upgrade: 'websocket', Connection: 'Upgrade', 'Sec-WebSocket-Key': 'AAAAAAAAAAAAAAAAAAAAAA==', 'Sec-WebSocket-Version': '13' }, ...headers.from ? { Origin: headers.from } : {} } }, a => { a.resume(); r(a.statusCode) })
    q.on('upgrade', (a, s) => { s.destroy(); r(a.statusCode) }).on('error', () => r(0))
  }))
  const here = `/gaga/pond/${room()}`
  is(same([await Promise.all(['/gaga/pond/', '/gaga/pond/ppppppp0', '/gaga/pond/ppppppppp', `${here}/`].map(p => knock(PORT, p))), [404, 404, 404, 404]]), 'not a number of a pond: 404')
  is(await knock(PORT, here, { plain: true }) === 426, 'not a WebSocket: 426')
  is(await knock(PORT + 2, here, { from: 'https://example.com' }) === 403 && await knock(PORT + 2, here) === 403, 'from another page, or from nowhere: 403')
  is(await knock(PORT + 2, here, { from: 'https://nm-technology.com' }) === 101, 'from our own page: come in')

  console.log('twenty of them')
  const A = room(), ducks = await flock(A, 20)
  is(same([ducks.map(d => d.me), Array.from({ length: 20 }, (_, i) => i)]) && ducks[19].of(11).length === 20, 'twenty get in, and the last one sees all of them')
  is(await code(new Duck(A)) === 4001, 'number 21: 4001')
  ducks[0].say(2, 900, 700)
  await wait(300)
  is(ducks.every(d => d.of(2).some(m => m[1] === 0 && m[4] === 900 && m[5] === 700)), 'one walks, and twenty hear where to')

  console.log('rubbish')
  const heard = ducks[1].all.length, any = n => Math.floor(Math.random() * n)
  const junk = [() => 'hello', () => '[4,"hello"]', () => '[[2,1,1]]', () => '[2,1.5,3]', () => '[2,1001,3]', () => '[2,-1,3]', () => '[2,1e2,3]', () => `[2,1,3${' '.repeat(90)}]`, () => `[${'9'.repeat(4000)}]`,
    () => '{"0":2}', () => '[5,0,2,0,0]', () => '[3,16]', () => '[4,64]', () => '[2,1]', () => '[2,1,3,4]', () => '[11,0,0]', () => '[99]', () => '[]', () => 'null', () => '', () => '[2,01,3]', () => new Uint8Array([91, 50, 93]), () => new Uint8Array(3000).fill(any(256)),
    () => String.fromCharCode(...Array.from({ length: 1 + any(70) }, () => 32 + any(90)))]
  const codes = []
  for (let i = 0; i < 1000;) {
    const d = await new Duck(A, { silent: true })
    await d.open
    for (let k = 0; k < 10; k++) d.raw(junk[i++ % junk.length]())
    codes.push(d.out)
    if (i % 40 === 0) await Promise.all(codes)
  }
  is((await Promise.all(codes)).every(c => c === 4000), 'a thousand of it: whoever talks like that is out, 4000')
  for (let i = 0; i < 9; i++) ducks[2].raw(junk[i]())
  await wait(300)
  is(ducks[1].all.length === heard && ducks.every(d => !d.code), 'nobody has heard any of it, and the pond stands')
  ducks[3].say(5, 0, 0, 5, 5); ducks[4].say(5, 0, 0, 9, 9); ducks[4].say(6, 0, 0)
  await wait(200)
  is(same([ducks[9].of(5).map(m => m[2]), [3]]) && !ducks[9].of(6).length, 'one hand for each cheek: the first one has it, and nobody else lets go of it')
  ducks[3].say(6, 0, 0); ducks[4].say(5, 0, 0, 9, 9)
  await wait(200)
  is(ducks[9].of(5).at(-1)[2] === 4 && ducks[9].of(6).length === 1, 'then it is free for the next one')

  console.log('too fast')
  for (let i = 0; i < 200; i++) ducks[19].say(3, 2)
  is(await code(ducks[19]) === 4006, '200 at a stretch: 4006')
  await wait(200)
  const echoes = ducks[5].of(3).length, t0 = Date.now()
  is(echoes >= 20 && echoes <= 30 && ducks[5].of(12).length === 1, `only the first ${echoes} got through, then it was gone`)
  ducks[6].say(4, 3)
  while (!ducks[7].of(4).length && Date.now() - t0 < 2000) await wait(2)
  is(Date.now() - t0 < 200 && ducks.slice(0, 19).every(d => !d.code), 'the other nineteen do not notice')

  console.log('corn and rope')
  ducks[8].say(7)
  await wait(200)
  for (const k of [12, 10, 11]) ducks[k].say(8, 1)
  await wait(300)
  const grabs = ducks.slice(0, 19).map(d => d.of(8).map(m => m.slice(0, 3)))
  is(grabs[0].length === 3 && same(grabs) && same(ducks.slice(0, 19).map(d => d.of(7))), 'three want the corn at once: all hear of the same order')
  is(new Set(grabs.map((g, i) => g[ducks[i].of(7)[0][5] % g.length][2])).size === 1, 'so it goes to one of them')
  for (const k of [0, 1, 2, 3, 4]) ducks[k].say(9, 1)
  await wait(300)
  is(same(ducks.slice(0, 19).map(d => d.of(9).at(-1))) && ducks[18].of(9).at(-1).length === 8, 'five at the rope: the same order and the same moment for all')
  await away(ducks.slice(5))
  const births = (await look(A)).births
  await wait(14000)
  const woke = await look(A)
  is(woke.births > births, 'the pond has had a nap')
  is(woke.room.rope?.who.length === 5 && woke.room.corn?.who.length === 3 && woke.lines === 5, 'and still knows of rope and corn')
  ducks[0].say(2, 500, 700)
  await wait(300)
  is(ducks.slice(0, 5).every(d => same([d.of(10).map(m => [m[2], m[3]]), [[0, 0]]])), 'one walks away while it turns: all fall, once')
  ducks[1].say(9, 1)
  await wait(300)
  is(ducks[2].of(9).at(-1)[1] === 2, 'and there is another rope')

  console.log('cut off')
  const twin = await new Duck(A, { pass: 1000 }).in()
  is(twin.me === 0 && await code(ducks[0]) === 4004 && !ducks[2].of(12).some(m => m[1] === 0), 'the same one once more: in its old seat, and the old line is out')
  is(twin.of(2).some(m => m[1] === 0 && m[4] === 500) || twin.of(11).some(m => m[1] === 0 && m[8] === 500), 'at its old place')
  await away([twin, ...ducks.slice(1, 5)])
  const left = await look(A)
  is(left.lines === 0 && left.kept === 0 && !left.room.corn && !left.room.rope && !left.room.corns && !left.hands, 'all gone: nothing is left')

  console.log('dozing')
  const B = room(), [one, two] = await flock(B, 2), quiet = new Duck(B, { silent: true })
  await quiet.open
  // (Only asks how late it is. One that has never said a word is cut off too, but hears of it here only when it goes itself.)
  quiet.say(0, 7)
  await wait(100)
  await ahead(200000)
  one.say(3, 0)
  const gone = [await code(two), await code(quiet)]
  is(same([gone, [1000, 4000]]), gone + ': no sign of life: out, and may come again; and no hello: out')
  const three = await new Duck(B).in()
  await ahead(901000)
  three.say(3, 0)
  is(await code(one) === 4003 && !three.code, 'a quarter of an hour without a word: 4003')

  console.log('water')
  await away([three])
  const used = await meter()
  is(used.secs > 20 && used.asks > 100, `the meter turns: ${Math.round(used.secs)} seconds, ${Math.round(used.asks)} requests`)
  const C = room(), [old] = await flock(C, 1)
  await meter({ secs: 72000, asks: 0 })
  is(await code(new Duck(room())) === 4002, '72,000 seconds: no new pond, 4002')
  const late = await new Duck(C).in()
  is(late.me === 1, 'the old one goes on')
  await meter({ secs: 0, asks: 40000 })
  is(await code(new Duck(room())) === 4002, '40,000 requests: the same')
  await meter({ secs: 80000, asks: 0 })
  await ahead(301000)
  // (Which is also longer than anybody may be without a sign of life.)
  old.say(3, 0)
  is(await code(old) === 4002 && [1000, 4002].includes(await code(late)), '80,000 seconds: everybody out')
  is(await code(new Duck(C)) === 4002 && await code(new Duck(room())) === 4002, 'and nobody in')
  await ahead(864e5)
  const [morning] = await flock(room(), 1)
  is(morning.me === 0, 'after midnight in Greenwich there is water again')
  await ask('?deaf=1')
  is(await code(new Duck(room())) === 4002, 'the meter does not answer: shut')
  await ask('?deaf=0')
  await away([morning])
} catch (e) {
  bad++
  console.error(e)
} finally {
  servers.forEach(s => s.kill())
  await wait(1500)
  rmSync(box, { recursive: true, force: true })
  console.log(`${good} good, ${bad} not`)
  process.exit(bad ? 1 : 0)
}
