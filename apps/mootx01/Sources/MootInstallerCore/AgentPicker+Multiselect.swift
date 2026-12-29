// AgentPicker+Multiselect.swift
//
// The hand-rolled ANSI multiselect `AgentPicker.pick` shows on an
// interactive terminal, driven by raw terminal mode (termios).

import Foundation
#if canImport(Glibc)
import Glibc
#endif

extension AgentPicker {
    // MARK: - ANSI multiselect (raw terminal mode)

    static func multiselect(
        all: [MCPClient],
        preChecked: Set<String>,
        tag: String
    ) -> [MCPClient]? {
        guard isInteractiveTerminal() else { return nil }

        var original = termios()
        guard tcgetattr(STDIN_FILENO, &original) == 0 else {
            // No controlling terminal we can configure — fall back.
            return nil
        }
        var raw = original
        // Drop canonical (line-buffered) mode and echo so keypresses are
        // delivered one byte at a time and the cursor keys we draw don't
        // double up with the terminal's own echo.
        raw.c_lflag &= ~(UInt(ECHO) | UInt(ICANON))
        // VMIN=1, VTIME=0: block until at least one byte is available.
        withUnsafeMutableBytes(of: &raw.c_cc) { ptr in
            ptr[Int(VMIN)] = 1
            ptr[Int(VTIME)] = 0
        }
        guard tcsetattr(STDIN_FILENO, TCSAFLUSH, &raw) == 0 else {
            return nil
        }
        defer {
            var restore = original
            _ = tcsetattr(STDIN_FILENO, TCSAFLUSH, &restore)
            // Make the cursor visible again in case we hid it.
            print("\u{1B}[?25h", terminator: "")
        }

        var checked = Set(all.filter { preChecked.contains($0.id) }.map { $0.id })
        var cursor = 0
        var firstDraw = true

        // Hide the cursor while we own the screen region.
        print("\u{1B}[?25l", terminator: "")
        print("Select agents to configure  (↑/↓ move · space toggle · a all · enter confirm)")

        func redraw() {
            if !firstDraw {
                // Move back up over the rows we drew last time.
                print("\u{1B}[\(all.count)A", terminator: "")
            }
            firstDraw = false
            for (i, client) in all.enumerated() {
                let box = checked.contains(client.id) ? "[x]" : "[ ]"
                let rowTag = preChecked.contains(client.id) ? tag : ""
                let pointer = i == cursor ? "›" : " "
                let line = "\u{1B}[2K \(pointer) \(box) \(client.displayName)\(rowTag)"
                print(line)
            }
        }

        redraw()

        // Read loop. Returns from inside on Enter / cancel.
        while true {
            var byte: UInt8 = 0
            let n = read(STDIN_FILENO, &byte, 1)
            if n != 1 { break } // EOF / error — stop reading and confirm the current selection.

            switch byte {
            case 0x03, 0x71: // Ctrl-C, 'q' → cancel (empty selection)
                print("")
                return []
            case 0x0D, 0x0A: // CR / LF → confirm
                print("")
                return all.filter { checked.contains($0.id) }
            case 0x20: // space → toggle current
                let id = all[cursor].id
                if checked.contains(id) { checked.remove(id) } else { checked.insert(id) }
                redraw()
            case 0x61: // 'a' → toggle all (check all unless all already checked)
                if checked.count == all.count {
                    checked.removeAll()
                } else {
                    checked = Set(all.map { $0.id })
                }
                redraw()
            case 0x6B: // 'k' → up
                cursor = (cursor - 1 + all.count) % all.count
                redraw()
            case 0x6A: // 'j' → down
                cursor = (cursor + 1) % all.count
                redraw()
            case 0x1B: // ESC — start of an arrow-key sequence: ESC [ A/B
                var seq: [UInt8] = [0, 0]
                let r1 = read(STDIN_FILENO, &seq[0], 1)
                let r2 = read(STDIN_FILENO, &seq[1], 1)
                if r1 == 1 && r2 == 1 && seq[0] == 0x5B { // '['
                    if seq[1] == 0x41 { // 'A' → up
                        cursor = (cursor - 1 + all.count) % all.count
                        redraw()
                    } else if seq[1] == 0x42 { // 'B' → down
                        cursor = (cursor + 1) % all.count
                        redraw()
                    }
                }
                // A bare ESC (no following bytes) is ignored.
            default:
                break
            }
        }

        // Loop exited via EOF: treat as confirm with current selection.
        return all.filter { checked.contains($0.id) }
    }
}
