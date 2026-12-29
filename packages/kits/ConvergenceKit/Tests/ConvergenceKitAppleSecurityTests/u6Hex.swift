import Foundation

func u6Hex(_ value: String) -> Data {
  Data(stride(from: 0, to: value.count, by: 2).map { offset in
    let start = value.index(value.startIndex, offsetBy: offset)
    let end = value.index(start, offsetBy: 2)
    return UInt8(value[start..<end], radix: 16)!
  })
}
