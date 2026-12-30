// Does with GAGA on a real Mac what a hand does, for .github/workflows/mac.yml: swift tools/mac_hands.swift FOLDER
// (Only there: people's own computers would have to allow it. GAGA itself never sends or listens to such events.)
import CoreGraphics
import Foundation
let out = CommandLine.arguments[1]
func wait(_ s: Double) { usleep(UInt32(s * 1e6)) }
func mouse(_ t: CGEventType, _ p: CGPoint, _ b: CGMouseButton = .left) {
  CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: b)?.post(tap: .cghidEventTap)
}
func shot(_ n: String) {
  let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); p.arguments = ["-x", "-C", "\(out)/\(n).png"]
  try? p.run(); p.waitUntilExit()
}
// Where it is: the largest window of ours that is on the screen (the other one, above it, has hearts and words).
func duck() -> CGRect {
  let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
  let ours = all.filter { $0[kCGWindowOwnerName as String] as? String == "GAGA" && ($0[kCGWindowLayer as String] as? Int ?? 99) < 20 }
    .compactMap { CGRect(dictionaryRepresentation: $0[kCGWindowBounds as String] as! CFDictionary) }
  return ours.max { $0.width * $0.height < $1.width * $1.height } ?? .zero
}
func at(_ y: Double) -> CGPoint { let d = duck(); return CGPoint(x: d.midX, y: d.minY + d.height * y) }
func press(_ p: CGPoint, _ held: Double = 0.08) { mouse(.mouseMoved, p); wait(0.3); mouse(.leftMouseDown, p); wait(held); mouse(.leftMouseUp, p) }
print("the egg:", duck())
for _ in 0..<4 { press(at(0.6)); wait(0.7) }
wait(9); shot("1-out"); print("the duck:", duck())
var p = at(0.45)
mouse(.mouseMoved, p); wait(0.3); mouse(.leftMouseDown, p); wait(0.3)
for i in 1...12 { mouse(.leftMouseDragged, CGPoint(x: p.x + Double(i) * 4, y: p.y)); wait(0.03) }
wait(0.3); shot("2-pull"); mouse(.leftMouseUp, CGPoint(x: p.x + 48, y: p.y)); wait(2)
p = at(0.5)
mouse(.mouseMoved, p); wait(0.3); mouse(.leftMouseDown, p); wait(0.2)
for i in 1...40 { mouse(.leftMouseDragged, CGPoint(x: p.x - Double(i) * 8, y: p.y - Double(i) * 5)); wait(0.02) }
wait(0.5); shot("3-lifted"); mouse(.leftMouseUp, CGPoint(x: p.x - 320, y: p.y - 200)); wait(3); shot("4-put"); print("put down:", duck())
p = at(0.5)
mouse(.mouseMoved, p); wait(0.3); mouse(.rightMouseDown, p, .right); wait(0.08); mouse(.rightMouseUp, p, .right); wait(1.5); shot("5-menu")
func key(_ k: CGKeyCode) {
  CGEvent(keyboardEventSource: nil, virtualKey: k, keyDown: true)?.post(tap: .cghidEventTap); wait(0.05)
  CGEvent(keyboardEventSource: nil, virtualKey: k, keyDown: false)?.post(tap: .cghidEventTap); wait(0.35)
}
func ours(_ layer: (Int) -> Bool) -> [CGRect] {
  (CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? [])
    .filter { $0[kCGWindowOwnerName as String] as? String == "GAGA" && layer($0[kCGWindowLayer as String] as? Int ?? 0) }
    .compactMap { CGRect(dictionaryRepresentation: $0[kCGWindowBounds as String] as! CFDictionary) }
}
print("with the menu:", ours { _ in true })
// Down twice and to the right: by the keys alone a second panel opens.
key(125); key(125); key(124); wait(0.6); shot("6-keys")
key(53); key(53); key(53); wait(0.8); shot("7-escaped")
// Again, and a press beside it puts it away.
mouse(.mouseMoved, p); wait(0.3); mouse(.rightMouseDown, p, .right); wait(0.08); mouse(.rightMouseUp, p, .right); wait(1.2)
press(CGPoint(x: 60, y: 300)); wait(1); shot("8-beside"); print("put away:", ours { _ in true })
// From the menu bar.
if let t = ours({ $0 == 25 }).first ?? ours({ $0 > 20 && $0 < 30 }).first {
  press(CGPoint(x: t.midX, y: t.midY)); wait(1.3); shot("9-bar"); key(53); key(53); wait(0.6)
} else { print("no icon of ours is found in the menu bar") }
shot("10-end"); print("at the end:", duck())
