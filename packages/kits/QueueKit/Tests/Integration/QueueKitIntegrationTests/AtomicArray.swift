actor AtomicArray<Element> {
    private var items: [Element] = []
    func append(_ e: Element) { items.append(e) }
    func snapshot() -> [Element] { items }
}
