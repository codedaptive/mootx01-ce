func tinyStopIDs(_ tokenizer: NuExtractQwenTokenizer) -> Set<Int32> {
    Set(["<|endoftext|>", "<|end|>", "<|im_end|>"].compactMap { tokenizer.specialID($0) })
}
