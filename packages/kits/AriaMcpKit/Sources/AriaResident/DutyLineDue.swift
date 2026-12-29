func dutyLineDue(lastRemaining: Int?, madeProgress: Bool, remaining: Int) -> Bool {
    lastRemaining == nil || madeProgress || remaining != lastRemaining
}
