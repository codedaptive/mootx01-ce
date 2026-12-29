// MLBench/String+padded.swift
//
// Left-pads the ml-bench report's seed hex with zeros.

extension String {
    func padded(to len: Int) -> String {
        if self.count >= len { return self }
        return String(repeating: "0", count: len - self.count) + self
    }
}
