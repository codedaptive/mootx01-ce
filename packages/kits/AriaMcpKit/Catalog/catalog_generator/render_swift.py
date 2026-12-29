def render_swift(constant, data):
    text = data.decode("utf-8")
    hashes = "#" * (_longest_guarded_run(text) + 1)
    swift = f'extension AriaCatalog {{\n    static let {constant} = {hashes}"""\n{text}\n"""{hashes}\n}}\n'
    return swift.encode("utf-8")


def _longest_guarded_run(text):
    longest, run, guarded = 0, 0, False
    for char in text:
        if char == "#" and guarded:
            run += 1
            longest = max(longest, run)
            continue
        guarded, run = char in '"\\', 0
    return longest
