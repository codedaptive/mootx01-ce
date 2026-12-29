extension ReceivedJSON {
    /// One open container of the structural scan. It holds no path: only
    /// the positions its path still matches, so each container costs the
    /// same however deep it sits (a path copied into every child would cost
    /// the square of the depth on bytes a peer controls).
    struct Container {
        let isObject: Bool
        /// An object at a dictionary position: its keys must be ASCII.
        let isDictionary: Bool
        /// Indices into the positions whose steps match this container's
        /// path so far and continue below it; empty once no position can be
        /// reached below it.
        let live: [Int]
        /// The object's latest key, kept only when the object is a
        /// dictionary or `live` is not empty.
        var key = ""
        /// The array's current element index.
        var index = 0
    }
}
