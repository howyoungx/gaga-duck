# 把鸭子放进你的网页

网页版的鸭子可以搬进任何网站。它自己有身体、脾气和声音，不联网，不认识你的网站，也不用账号。你的网站里要是有一个助手，还能让助手借它的身子：办事时它用动作演出来，回答从它的气泡里出来，点它旁边的小按钮就能跟助手说话。

数据都由你的网站自己取，再告诉它一声「现在在干什么」「说到哪儿了」。鸭子这边只有下面这张接口表。

## 拿哪些文件

都在 [`site/`](../site) 里，放进同一个文件夹，名字不要改：

| 文件 | 是什么 | 传输大小（gzip 后） |
|---|---|---|
| `gaga.wasm` | 整只鸭子 | 约 2.4 MB（不压缩 6 MB，所以服务器要开压缩） |
| `gaga.js` | 网页这一半：画面、鼠标、手指、声音 | 14 KB |
| `nest.js` | 在旁边算声音、孵鸭子的 worker | 1 KB |
| `snap.js` | 把它的照片放上剪贴板 | 1 KB |
| `aide.js`、`aide.css` | 助手的气泡和小按钮 | 7 KB、3 KB |
| `menu.js`（可选） | 它的右键菜单，样子要你自己给，见下面 | 4 KB |

四个脚本是原样能跑的模块，不用打包。要是你用打包工具，请把这个文件夹当静态文件原样放着：`gaga.js` 按自己所在的位置去找 `gaga.wasm` 和 `nest.js`。

- 它们要和网页**同一个来源**（浏览器不让 worker 来自别的网站）。
- `gaga.wasm` 要以 `application/wasm` 的类型送出去，不然它不肯出来。
- 这几个文件是一套。换新版时一起换，别让浏览器拿到一半新一半旧：文件夹名里带上版本号最省事。
- 许可：把 [LICENSE](../LICENSE) 和 [第三方许可.txt](第三方许可.txt) 一起放上去。代码是 MIT；GAGA 这个名字和鸭子的长相，不赚钱随便用，要拿去卖东西先来说一声（见 [README](../README.md) 的「许可」）。

## 最短能跑的例子

三个文件，鸭子的那一套放在旁边的 `gaga/` 里。点「叫它出来」才下载，再点一下就整只拆掉，记得的事留着。

`index.html`

```html
<!doctype html>
<html lang="zh-CN">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>鸭子来了</title>
<link rel="stylesheet" href="gaga/aide.css">
<link rel="stylesheet" href="pet.css">
<script type="module" src="pet.js"></script>
<body>
<button class="call" type="button">叫它出来</button>
<div class="stage"></div>
</body>
</html>
```

`pet.css`

```css
/* 它的舞台：盖住整个窗口，可是点得穿。 */
.stage { position: fixed; inset: 0; z-index: 50; overflow: hidden; pointer-events: none }
.duck, .duck-grip { position: absolute; left: 0; top: 0 }
.duck { outline: 0; will-change: transform; transition: opacity .2s }
.duck-grip { pointer-events: auto; touch-action: none; -webkit-touch-callout: none }
.stage[data-duck="hidden"] .duck, .stage[data-duck="hush"] .duck, .stage[data-duck="gone"] .duck { opacity: 0 }
/* 这两个类由它挂在 <html> 上：鼠标在它身上、它在手里。 */
.on-duck, .on-duck * { cursor: grab !important }
.holds-duck, .holds-duck * { cursor: grabbing !important; user-select: none !important; -webkit-user-select: none !important }
```

`pet.js`

```js
const stage = document.querySelector('.stage'), call = document.querySelector('.call')
const KEY = 'gaga'
const load = () => { try { return localStorage.getItem(KEY) ?? '' } catch { return '' } }
const save = text => { try { localStorage.setItem(KEY, text) } catch { /* 存不下，它就忘了，不要紧 */ } }

const open = async () => {
  const [{ gaga }, { aide }] = await Promise.all([import('./gaga/gaga.js'), import('./gaga/aide.js')])
  const duck = await gaga(stage, { kept: load(), x: innerWidth < 640 ? 0.5 : 0.7, ground: () => stage.clientHeight - 16 })
  const helper = aide(duck, stage, { label: '和助手说话', open: from => console.log('打开对话', from) })
  const keep = () => save(duck.memory)
  const clock = setInterval(keep, 60000)
  window.addEventListener('pagehide', keep)
  duck.on('ask', what => { if (what === 'save') keep() })
  const close = () => {
    clearInterval(clock)
    window.removeEventListener('pagehide', keep)
    helper.close()
    save(duck.close())
  }
  return { duck, helper, close }
}

let pet = null
call.addEventListener('click', async () => {
  call.disabled = true
  try {
    if (pet) [pet] = [null, pet.close()]
    else pet = await open()
  } catch (e) {
    console.error('它今天不来', e)
  }
  call.textContent = pet ? '收起来' : '叫它出来'
  call.disabled = false
})
```

## 让助手借它的身子

取数据是你的事，每走一步告诉它一声就行。比如回答是一段一段来的：

```js
const answer = async question => {
  const { helper } = pet
  helper.state('thinking')
  let text = ''
  try {
    for await (const piece of yourAssistant(question)) {          // 你自己的函数
      if (piece.tool) { helper.state('running', { tool: piece.tool }); continue }
      helper.state('writing')
      helper.say(text += piece.text)                              // 每次给全文，不是这一小段
    }
    helper.say(text, { done: true })
    helper.state('ok')
  } catch {
    helper.state('error')
  }
}
```

要人点头才能办的事，用 `helper.ask('要把会改到下午三点吗？')`，按下「去看看」时 `open('ask')` 被调用，在那里打开你自己的确认框。确认永远在你的页面上做：气泡里的按钮只是带路。

### `aide(duck, stage, { label, open })`

| 写法 | 做什么 |
|---|---|
| `label` | 小按钮的名字，鼠标停着和读屏时用。不给就是「和助手说话」 |
| `open(from)` | 有人要说话。`from` 是 `'button'`（点小按钮）、`'bubble'`（点气泡）或 `'ask'`（按「去看看」） |
| `helper.state(name, { tool })` | 换状态，名字见下表。`tool` 是正在用的工具，在气泡里以小字显示，可以没有 |
| `helper.say(text, { done })` | 到目前为止的**整段**回答，说多少次都行，页面一帧最多改一次。`done: true` 表示说完了，过一会儿气泡自己收起来 |
| `helper.ask(text)` | 等人点头：气泡里是这句话和「去看看」。状态自己变成 `waiting` |
| `helper.clear()` | 收起气泡 |
| `helper.button(show)` | 显示或收起小按钮 |
| `helper.close()` | 气泡和按钮全部拆掉，鸭子恢复平常 |

回答只当纯文字显示，不认 HTML 和 Markdown；里面写完整的 `http`、`https` 链接能点，在新页面打开。

### 状态

| 名字 | 它在干什么 | 多久 |
|---|---|---|
| `idle` | 平常的鸭子 | |
| `thinking` | 翅膀托着嘴往上看 | 一直演到换成别的 |
| `running`（`preparing` 一样） | 在小桌上敲键盘 | 一直演到换成别的 |
| `writing` | 写字 | 一直演到换成别的 |
| `retry` | 挠挠头再来 | 一直演到换成别的 |
| `waiting` | 举着「？」小牌等你 | 一直演到换成别的 |
| `ok` | 办完了，得意 | 演一次，两三秒 |
| `stopped` | 被叫停 | 演一次，两三秒 |
| `error` | 冒烟了，拿翅膀扇 | 演一次，两三秒 |

不认识的名字当 `idle`。同一个状态说两遍不会重来。

人永远在前面：捏它、拎它、喂它、开着菜单、一起玩的时候，还有它睡着、藏着、不在的时候，它先不演，状态记着，能演了自己接上。这时气泡和按钮停在右下角，话照样带到。没有气泡，只要动作，就直接用 `duck.aide(name)`：返回 `true` 是在演（或马上演），`false` 是此刻演不了，或者本来就是 `idle`。

气泡的颜色、字体、宽度和右下角的位置，用 `aide.css` 开头那些 `--gaga-aide-…` 变量改：在你自己的样式里写 `.gaga-aide-root { --gaga-aide-accent: … }`，放在 `aide.css` 后面。

## 鸭子

`const duck = await gaga(stage, { … })`。`stage` 是一个空元素，它的桌面就那么大。

| 选项 | 是什么 |
|---|---|
| `kept` | 上次存下的那段文字，没有就不给 |
| `x` | 第一次站在哪儿，0 最左，1 最右。手机上给 `0.5`，两边的牌子和按钮才都放得下 |
| `ground()` | 脚踩在离舞台顶多少像素的地方。离底边留十几像素，小桌的腿才不会被切掉 |
| `roof()` | 顶上多少像素不归它，比如你的导航栏 |
| `zoom()` | 多大，1 是中号（高约 190 像素） |
| `program` | 换一种办法拿 `gaga.wasm`：一个 `fetch(…)` |

常用的几样，别的写在 `gaga.js` 的注释里：

| 写法 | 做什么 |
|---|---|
| `duck.on(what, f)` | 听它说。返回一个函数，叫一下就不听了 |
| `duck.memory` | 它记得的事，一段文字 |
| `duck.command(1)`、`duck.command(4)` | 藏起来，再出来。程序还在，回来不用等 |
| `duck.hush(true)` | 你的页面在放全屏的东西：它先躲开，`false` 再出来 |
| `duck.fit()` | `ground`、`roof`、`zoom` 的结果变了，告诉它一声。窗口变大变小它自己知道 |
| `duck.again()` | 它自己走了（右键菜单里的「退出」），请它回来 |
| `duck.close()` | 整只拆掉，返回它记得的事 |

`on` 里用得上的：`'ask'`（`'save'` 该存了，`'quit'` 它走了，`'hide'`、`'show'` 它藏了又出来，`'broken'` 它出错太多次，不再起来）、`'say'`（它自己说的话）、`'menu'`（在它身上按了右键，给出 `x`、`y`）。

你的页面上有东西要盖在它前面（对话框、菜单），除了 `z-index` 比舞台高，再给那个元素加一个 `data-above` 属性，它就不会在底下抢走点击。

## 存档

存档就是一段几百到几千字的纯文字，放哪儿都行：`localStorage`，或者跟着你的账号存在服务器上。

- 出来时给：`gaga(stage, { kept: text })`。空的、坏的都不要紧，它当自己是新来的。
- 存：听到 `'ask'` 的 `'save'` 时，每分钟一次，离开页面（`pagehide`）时，各存一次 `duck.memory`。
- 拆掉时：`duck.close()` 把最后那份还给你。拆掉以后 `duck.memory` 也还读得到。
- 助手的状态和说过的话不在里面。
- 同一个人开着两页，就是两只鸭子，后存的盖掉先存的。在意的话，照 `site/page.js` 里的 `newer` 比一比。

## 收起和拆掉

- **先藏一会儿**：`duck.command(1)`，再来 `duck.command(4)`。页面切到后台或舞台滚出窗口时，它自己就停，不用管。
- **完全拆掉**：先 `helper.close()`，再 `duck.close()`（用了菜单就再早一步 `menu.end()`）。动画循环、监听器、worker、声音、画布都没了，`<html>` 上的类和舞台上的标记也清掉，内存还给浏览器。想再要一只，重新 `gaga(stage, { kept })`。
- 拆掉以后手里的 `duck` 再叫什么都没有用，也不会出错。

## 安全策略（CSP）

下面这一条是最小的，上面的例子在 Chromium 里就是在它底下跑通的（Safari 和 Firefox 没有单独试）：

```
default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'self'; style-src 'self'
```

| 要允许 | 为什么 |
|---|---|
| `script-src 'self'` | 那几个脚本 |
| `script-src 'wasm-unsafe-eval'` | 编译 `gaga.wasm`。只放行 WebAssembly，不放行 `eval` |
| `connect-src 'self'` | 去拿 `gaga.wasm` |
| `worker-src 'self'` | `nest.js`。没写这一项时浏览器看 `script-src`，也行；真的不许的话，它照样出来，可是没有声音 |
| `style-src 'self'` | `aide.css` 和你自己的样式。不需要 `'unsafe-inline'` |

不需要图片、字体、媒体、内嵌框架，也不向别的网站要任何东西。

## 要不要它的菜单

不装 `menu.js`，右键点它什么也不弹；捏它、拎它、逗它都照常。装上，它就多出喂它、一起玩、换装、设置这些：

```js
import { menus } from './gaga/menu.js'
const menu = menus(duck, () => {})
duck.on('menu', at => menu.open(at))
```

`menu.js` 只搭架子，样子在 `site/style.css` 的「the menu」那一段，连同开头 `:root` 里的颜色、`margin: 0` 和 `button` 那两行一起抄走。类名是 `.menu`、`.panel`、`.note` 这些常见的字，和你的撞上了就改一改；`.menu` 的 `z-index` 要比舞台高。拆掉鸭子之前先叫 `menu.end()`。
