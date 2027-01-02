# GAGA · 一只住在桌面上的白胖鸭

Windows 和 Mac 桌面宠物，用 Rust 从头写的：下载 3 MB，不用安装，不联网。网页里也能玩，还能发条链接，和朋友待在同一片池塘里。

浑身都软，就嘴硬。捏脸、捏肚子会 duang duang 弹；捏翅膀扇两下，捏嘴巴嘎嘎叫；能喂、能揉、能一起玩，陪它健身（举一下，偷咬一口杠铃）、读书（你翻页，它念，全念错）、捉迷藏（它捂住眼睛，就算藏好了）、上班（它举条子，你盖章，盖一张应验一张）、洗澡（泡泡堆在哪儿，它就是谁）、画肚皮（画张嘴，那张嘴专拆它的台）；叫它玩，它先说不去，其实脚已经去了。几天没人理，它会难过，会背上小包袱去芦苇塘待一阵；晚上自己上床睡觉。

<p align="center">
  <img src="docs/img/cheek.webp" width="26%" alt="捏脸：往外拉，像麻薯一样长">
  <img src="docs/img/wing.webp" width="26%" alt="捏翅膀，它扇两下">
  <img src="docs/img/feed.webp" width="26%" alt="喂它吃甜玉米">
  <img src="docs/img/night.webp" width="16%" alt="十点半自己上床睡觉">
</p>
<p align="center">
  <img src="docs/img/rope.webp" width="40.5%" alt="跳绳：两只小鸡摇绳，你点一下它跳一下">
  <img src="docs/img/catch.webp" width="53.5%" alt="接零食：天上掉吃的，手往哪边，它往哪边跑">
</p>
<p align="center">
  <img src="docs/img/gym.webp" width="31%" alt="陪它健身：杠铃两头是西瓜，举一下，偷咬一口">
  <img src="docs/img/read.webp" width="31%" alt="陪它读书：你翻页，它念，全念错了">
  <img src="docs/img/hide.webp" width="31%" alt="捉迷藏：它捂住眼睛，就算藏好了；缩成一个桌面图标，名牌上写着「不是鸭子」">
</p>
<p align="center">
  <img src="docs/img/work.webp" width="31%" alt="上班：它举请假条，你盖章，盖一张应验一张">
  <img src="docs/img/bath.webp" width="31%" alt="洗澡：泡泡堆在哪儿，它就当自己是谁">
  <img src="docs/img/paint.webp" width="31%" alt="画肚皮：给它肚皮画张嘴，那张嘴专说它不肯说的真话">
</p>

**先玩一下**：<https://nm-technology.com/gaga/>（网页版，电脑和手机都行）　·　**下载 Windows 版、Mac 版**：[Releases](../../releases/latest)　·　[English](#english)

## 启动、使用、退出

1. **启动**：下载 `GAGA-windows.zip`，解压，双击 `GAGA.exe`。不用安装；Windows 10、11 都行。跳出蓝框就点「更多信息 → 仍要运行」（程序没有签名，电脑不认识它）。
   **Mac**（macOS 11 以后，M 芯片和 Intel 都行）：下载 `GAGA-mac.zip`，双击解压，把 `GAGA` 拖进「应用程序」，双击。第一次会说打不开：点「完成」，再到「系统设置 → 隐私与安全性」往下翻，点「仍要打开」。以后就不问了。
2. **使用**：按住身上哪儿都能捏，拉远就整只拎起来，放哪儿它就住哪儿（放到屏幕最左边或最右边，它会躲出去只露半张脸，点一下就回来；拎太高，在屏幕上半截松手，它得自己想办法下来：呆毛直升机、跳伞、滑雪、坐电梯）；右键是菜单：喂它、一起玩（跳绳、捉迷藏、洗澡……不想选就点「随便，你挑」）、学本事（健身、读书、上学、上班、学骑车）、它的抽屉（换装、小窝、小本子）、串门（挂门牌、喊邻居来、去朋友家）、歇会儿（哄它睡、举个牌、安静陪着）、设置（大小、声音、作息、嘴硬不嘴硬）。
3. **隐藏**：右键 → 隐藏；点右下角的鸭子头，或再双击一次 `GAGA.exe`，它就回来。
4. **退出**：右键 → 退出，说声再见就走（不到一秒），后台不留东西。
5. **换新的**：解压以后双击新的 `GAGA.exe`，旧的自己让位，它记得的事都在；再把旧文件删掉。想拿新的直接盖掉旧的，先右键退出。

更细的说明在 [docs/使用说明.txt](docs/使用说明.txt)（下载包里也有一份）。

## 新玩法

- **换装**：草帽、围巾、圆眼镜、领结……八样里挑一样，戴上就一直在桌面上。它说不是给你看的。

- **学骑车**：你推着车尾走，它看着前面说你扶得真稳。其实你早放手了。

- **拔河**：它嘴里叼着绳子，你拉木环那一头。它往后仰得很认真，快输了就说方向不太对。

- **打年糕**：它跳起来用屁股砸面团，你趁它在半空翻面。手一直不拿开，它就悬着扑腾。

- **唱歌**：你的鼠标是指挥棒，举多高它长多长，调子跟着走。举着不动，它也不敢停。

- **瞪眼**：鼠标停在它脸上别动，它就认定你在跟它比。撑不住了，它贴上两只纸眼睛接着瞪。

- **倒挂**：拎到屏幕最上边放手，它脚一粘就倒挂下来。拉一下呆毛，咔哒，它当自己是吊灯。

- **咬钩**：鼠标在它嘴边慢慢晃，它一口叼住箭头，整只挂在上面荡。晃猛了甩飞，不理它就越挂越长。

- **颠鸭子**：拎起来松手，掉下来时点它一下，它就弹上去，一下换一个姿势。落地了它说是自己会飞。

- **绕晕它**：鼠标绕着它快快画两圈，它跟着拧成麻花，然后晕给你看，说是地在转。反着绕能拧回来。

- **整点报时**：有的整点它自己当布谷钟，总是多嘎一声或少嘎一声，还嘴硬。

- **打气**：按一下气泵，鼓起来的不是肚子，是一只脚。把鼓的地方按下去，气就搬家。

- **长大**：新来的从小毛球养起，头顶扣着半块蛋壳。每天陪它一会儿，浑身一痒，抖掉一身毛，长出两只大脚。它说是地板调低了。只长不退，断多久都不要紧。

- **小时候的玩法**：同一张菜单，趁它小玩一遍，长大再玩一遍，是两出戏。小毛球躲猫猫，是半块蛋壳自己在走；洗澡拿蛋壳当船；拔河它就是拖把。半大唱歌破音，证件照长出画框，打年糕打出一双年糕鞋。

- **性子**：你们常做什么，它就长成什么样。爱读书的翻一本不存在的书，有力气的抬自己的脚，有派头的朝空桌面鞠躬，好捏的自己按自己的脸。日子越久越没救，它说是天生的。

- **翻旧账**：隔些天，它从背后掏出小本子，念一笔账给你听。数字全是真的，罪名全是它编的。戳它一下，它就「销账」。

- **上学**：小鸡当老师，你递纸条，它躲在后面抄，抄完把纸条吃了。十二天毕业，帽子一扔扣住老师。

- **小窝**：陪它玩就攒豆子，换小东西摆进它身边的木箱。两只小鸡抬着送来，它指挥左、右、左，把人家转晕了。长大以后，箱子里还会自己多出东西来，问它，它说本来就在那儿。

- **小本子**：一天一页嘴硬日记，真心话那半句它拿翅膀挡着。合上时本子夹住它的呆毛，它装没事。

- **小毛病**：打喷嚏、蔫呆毛、肚子咕噜。药勺递过去它扭头，你拿走，它追过来连勺子一起叼走。

- **三只碗**：猜豆子扣在哪只碗下面。三只都是空的，豆子明明鼓在它自己脸上。

- **证件照**：不拍的时候它完美无缺，快门一按就毁。四张印出来排成一条，能复制了发给朋友。

## 芦苇塘：它去串门，它说不熟

- **挂门牌**：给它的家起个名字，拨两格转轮就行，不用打字。它凑近念一遍，一个都不满意，趁你不看自己多拨一格；钉的时候钉歪、砸扁，最后一下砸在自己脚趾上。

- **来客人**：有人敲门，它装不在家，脚边的玉米已经推过去了。两只都说自己是路过的，照镜子、背对背坐着、把一根玉米让来让去，谁也没吃着。来的还有纸箱邻居，箱子上写着「不是快递」，洞里有两只眼睛在看你。

- **叫它去串门**：抄一条链接贴给朋友，朋友点开，它就到了；走的时候带一张回条。回条拖到桌面那只身上，它倒着看完，吃了，留下礼物。不用账号，也不经过服务器：东西都写在链接 `#` 后面，那一段不会发给网站。

- **来客本**：谁来过、戴了什么、留了什么。它写的评语拿胶带挡着，你一点，它就去挡下一行。

- **别的宠物也能来**：门牌长什么样是公开的，照着 [docs/town/门牌格式.md](docs/town/门牌格式.md) 做一张，猫、青蛙、机器人都进得了门。做好了用 `python3 tools/town/check.py` 查一遍。

- **让你的 agent 叫它**：设置里勾上，它掏出一只纸杯。agent 干完活打个纸杯电话给它，它听完告诉你：「哦，做完了。一般。」用的是 MCP，在 agent 那边加一个服务，命令是 GAGA 程序自己，后面加 `--claw`。平时关着，不开端口；Windows 和 Mac 版有，网页版没有。写法和它能做的几件事在 [docs/town/小爪.md](docs/town/小爪.md)。

## 朋友池塘：谁请你们来的？

打开 <https://nm-technology.com/gaga/tang>，点「叫朋友来」，把链接贴给朋友。朋友点开，就在同一片芦苇塘里，最多二十只，谁动一下大家都看得见。

- **捏别人的脸**：按住，拉。那边那位看见自己的脸歪过去了。松手，脸弹回去，捏的那只反而一屁股坐下。
- **抢玉米**：几张嘴叼住同一根，拉长、弯掉，「啵」，一只抱着玉米滚出去，剩下的说：「让你的。没站稳而已。」
- **跳大绳**：喊「跳！」就点，点哪儿都行。一只绊倒，全体躺下，谁也不看谁。
- **没人的时候**：它说「没人。正好。」，纸箱邻居一点一点挪过来，最后背靠背坐着。

塘里打不了字，只有动作和它自带的嘴硬话。没有列表，不匹配陌生人，不用注册；没有链接就进不来，有链接的都进得来，所以链接只贴给想见的人。

它要经过服务器：塘号，和你那只的名字、长相、动作，转给同一个塘的人。不存下来，人走光，塘就散。用的是免费的服务器，一天有个数，用完了木牌上写着「今天水满了。明天再来。」桌面版没有这一样，照旧不联网。

别的宠物也能下水，协议在 [docs/town/池塘.md](docs/town/池塘.md)。想在自己电脑上开一片：`tools/pond.sh --wasm`。

## 放进你自己的网页

网页版能搬进任何网站，站里的助手还能借它的身子：办事时它演出来，回答从它的气泡里出来。要拿哪些文件、最短的例子和接口表，都在 [docs/embed.md](docs/embed.md)。

## 它不做什么

桌面版不联网，不看你在按什么，不弹广告，没有等级和抽卡，不会偷偷跟着电脑启动。这不只是说说：[`tools/build.sh`](tools/build.sh) 编完会把程序翻一遍，里面只要有监听键盘、读别的程序或联网的系统接口，就不算编成。不放心就[自己编一份](#自己编)：编出来的 `GAGA.exe` 和下载里的那一只逐字节相同。

放着不管时约占一个核的 1% 到 3%（看电脑新旧）。内存刚打开时 9 MB；每样都玩过一遍以后二十几 MB，就停在那儿（真 Windows 上连着玩了快五个小时量的）；睡着时再多十来 MB，床也要占地方。想自己量，在 `GAGA.exe` 旁边打开命令行，输入 `.\GAGA --measure 60`。没有用浏览器内核，也不用显卡：每一张画都是自己算出来的。

## 仓库里有什么

| 文件夹 | 是什么 |
|---|---|
| `crates/core` | 整只鸭子：形象、骨架、软体弹簧、画图、动作、心情、声音、台词、菜单、存档。没有任何平台代码 |
| `crates/mac` | Mac 外壳：同样的两扇窗，菜单栏上的鸭子头 |
| `crates/win` | Windows 外壳：两扇透明窗口、右键菜单、托盘、播放声音、存档文件 |
| `crates/web` 与 `site/` | 网页版：同一只鸭子编成 WebAssembly，加上那张网页 |
| `crates/studio` | 摄影棚：不开窗口，把任何动作画成一张连环图，改动作时靠它看效果、测速度 |
| `pond/` | 朋友池塘的服务器，一个 Cloudflare Worker：只管谁先谁后，不写存档，不写日志。只有网页上那一页用它 |
| `docs/` | [结构，和写新动作的规矩](docs/architecture.md)、[设计稿：长相、手感、心情、作息的全部规则](docs/design.md)、[要做到的事](docs/requirements.md)、[声音是怎么合成的](docs/sound.md)、[在真 Windows 上逐条检查](docs/真机检查.md) |
| `tools/` | 打包、录动画、检查网页、在 Linux 上用 Wine 真的跑 exe（要装哪些，`tools/wine.sh` 开头写着）、在 GitHub 的真 Windows 上像人一样用一遍 |

代码注释是英文，文档是中文。

## 自己编

在 Linux 上编，出来的就是 Windows 程序和网页。要四样东西：

- [Rust](https://rustup.rs)（用的是 1.101），加两个目标：
  `rustup target add x86_64-pc-windows-gnullvm wasm32-unknown-unknown`
- [llvm-mingw](https://github.com/mstorsjo/llvm-mingw/releases)（用的是 20261215 的 `ucrt` 版）：解压，把里面的 `bin` 放进 `PATH`
- C 编译器，Rust 链接时要用（Ubuntu、Debian：`sudo apt install build-essential`；只编网页版不用）
- Python 3

```
tools/build.sh                                      # 编出 site/GAGA-windows.zip 和 site/gaga.wasm
python3 -m http.server -b 127.0.0.1 -d site         # 开那张网页：http://127.0.0.1:8000
cargo test --profile quick -p gaga-core --lib       # 规则、手感、画图的测试；去掉 --lib 是全部，要久得多
cargo test --profile quick -p gaga-web -p gaga-win  # 两个外壳的测试
cargo run --profile quick -p studio -- looks        # 把所有表情画成一张图：shots/looks.png
tools/pond.sh --wasm                                # 在自己电脑上开一片池塘（要 Node 22）；服务器的测试是 node tools/pond_test.mjs
```

只想改网页版的话，不用装 llvm-mingw：`cargo build --release -p gaga-web --target wasm32-unknown-unknown && cp target/wasm32-unknown-unknown/release/gaga.wasm site/`。

[`ci.yml`](.github/workflows/ci.yml) 里是同样的步骤，每次改动都在一台全新的电脑上从头走一遍。

## 正在做

- 再教它几样能一起做的事。想添一样自己的，照 [docs/architecture.md](docs/architecture.md) 里「写一样『一起做』」那一节，一样一个文件夹，登记一行，再把 `READY` 加一，就进菜单。

## 想改它

- **教它一个新动作**：小动作最快：在 `crates/core/src/acts/gesture.rs` 的 `pose()` 里加一段，名字写进 `ALL`（画得出来）和 `SMALL`（它自己会想起来做），再 `cargo run --profile quick -p studio -- act gesture with=名字`，连环图在 `shots/act-gesture.png`。要自己一个文件的，照 `acts/here.rs` 写，在 `acts/mod.rs` 登记两处：`pub mod 名字;` 和 `by_name` 里的一行。规矩在 [docs/architecture.md](docs/architecture.md)。
- **改台词**：都在 `crates/core/src/lines.rs`。每句不超过 16 个字，不说教，不卖惨。改完跑 `cargo test --profile quick -p gaga-core --lib -- lines:: text::`，不合规矩的会被点名；要是说缺字，换个字，或照 `tools/letters/make.py` 开头重做字库。
- **换嗓子**：`crates/core/src/synth/recipe.rs` 开头换一个数，三种里挑，[先听一听](docs/quack/README.md)。
- **报毛病**：开个 issue，写上 Windows 版本、屏幕缩放、怎么弄出来的；有录屏最好。

## 许可

**代码**按 [MIT](LICENSE) 许可，声音、台词、道具都是代码写出来的，也算在内：随便用、随便改，留着那份许可和署名就行。

**GAGA 这个名字、图标，和这只鸭子的长相**：不赚钱的随便用，改过的版本也可以发给别人，写明是改过的就好。要拿去卖（做周边、放进收费或带广告的程序），请先开个 issue 问一声。

有两样是别人的，各按各的许可：

- **字**：`crates/core/assets/letters.bin` 和 `site/font/` 里的两个字体，是用资源圆体（Resource Han Rounded）做的，按 [SIL OFL 1.1](crates/core/assets/OFL.txt)：不能单独拿去卖，改了也还得是 OFL。
- **几个造型公式**：代码里写着 After Inigo Quilez 的那几处，照他公开的写法改的，也是 MIT。

这两份和程序里别的零件的许可原文，都在 [docs/第三方许可.txt](docs/第三方许可.txt)，随压缩包和网页一起给；整个拿去再发时，请把它也带上。

---

## English

**GAGA is a soft, round, white duck that lives on your Windows or Mac desktop.** Pull its cheek and it stretches like mochi and wobbles back; pinch a wing and it flaps twice; pinch its beak and it quacks. Feed it, rub it, play with it. Lift weights with it (every lift costs the barbell a bite), turn the pages while it reads to you and gets all of it wrong, play hide and seek (it covers its eyes, so it is hidden), stamp its requests for leave at the office, wash it into a lion or an old man with a beard of foam, or draw a mouth on its belly, which then tells the truth. Ask it to play and it may talk back first, while its feet are already on their way. Leave it alone for days and it gets gloomy, packs a bundle and goes to the reeds for a while. At half past ten it climbs into its own little bed.

- **Try it in the browser**: <https://nm-technology.com/gaga/> · **Download**: [latest release](../../releases/latest) (Windows 10/11, a 3 MB zip, nothing to install; it is not signed, so Windows asks once: *More info → Run anyway*). It speaks Chinese.
- **To update**, unpack the new zip and double-click the new `GAGA.exe`: the old one makes way, and nothing is forgotten. Then delete the old file. (To copy the new file over the old one, quit the duck first.)
- **The desktop duck uses no network, no keyboard hooks, no ads.** The build refuses a program that contains any such system call.
- **It goes visiting.** Give its home a name with two wheels, call for a neighbour (who comes as a box on two feet, marked "not a parcel"), or copy a link for a friend: they open it, and your duck walks in through the door. Both insist that they are only passing by. There is no account and no server: everything is in the link, behind the `#`. The format is open to other pets ([docs/town/门牌格式.md](docs/town/门牌格式.md), in Chinese).
- **The pond of friends**, in the browser only: open <https://nm-technology.com/gaga/tang>, send the link, and up to twenty ducks share one pond. Pull each other's cheeks, fight over a corn, leap over one long rope and all fall down. There is no typing, no list of ponds, no strangers matched, no account. This one does go through a server: the number of the pond, and your duck's name, looks and moves are passed on to those in the same pond, and not kept. When the last one leaves, the pond is gone.
- **Your agent can call it.** Tick one line in its settings (it is off by default) and add `GAGA --claw` as an MCP server over stdio. When the work is done it takes the call on a paper cup, and tells you in its own words: "Oh. Done. Average." It passes on none of the agent's words, and gives away nothing but how it is. See [docs/town/小爪.md](docs/town/小爪.md).
- **Light**: 1% to 3% of one core when left alone. 9 MB of memory at first, 25 to 30 once everything has been played, and no more after five hours of that; some ten more while it is in bed. Measure it yourself with `.\GAGA --measure 60`. No browser engine and no GPU: a small software renderer of its own draws every picture.
- **One duck, two shells**: `crates/core` is the whole duck in plain Rust without platform code; `crates/win` puts it on a Windows desktop, `crates/web` into a page as WebAssembly.
- **Build** (on Linux): Rust with the targets `x86_64-pc-windows-gnullvm` and `wasm32-unknown-unknown`, [llvm-mingw](https://github.com/mstorsjo/llvm-mingw/releases) in your `PATH`, a C compiler (`cc`), Python 3; then `tools/build.sh`. Tests: `cargo test --profile quick -p gaga-core --lib`.
- **Licence**: the code, and with it the sounds, words and props, is under the [MIT licence](LICENSE). The name GAGA, its icon and the duck's looks are free for anything that makes no money, changed versions too (just say that they are changed); if you want to sell something with them, please open an issue first. Two things are other people's: the letters in `crates/core/assets/letters.bin` and `site/font/` are made from Resource Han Rounded and stay under the [SIL OFL 1.1](crates/core/assets/OFL.txt); a few shape formulas are adapted from Inigo Quilez (MIT). All notices are in [docs/第三方许可.txt](docs/第三方许可.txt): pass them on with the program.
