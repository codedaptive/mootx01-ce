// StressTest/Mode.swift
//
// How a stress-test cell calls the op: the batched method or a caller-side loop.

enum Mode: String {
    case batched
    case sequential
}
