import pytest
from conftest import swift_literal_value

from catalog_generator.render_swift import render_swift


@pytest.mark.parametrize("data, hashes", [
    (b'{\n  "a": 1\n}\n', "#"),
    (b'{"x": "a\\"#b"}\n', "##"),
    (b'["\\\\##", "\\"""#"]\n', "###"),
    (b'["a###"]\n', "#"),
    (b'["\xc3\xa9"]\n', "#"),
])
def test_render_swift(data, hashes):
    swift = render_swift("mcpJSON", data).decode("utf-8")
    assert swift.startswith(f'extension AriaCatalog {{\n'
                            f'    static let mcpJSON = {hashes}"""\n')
    assert swift.endswith(f'\n"""{hashes}\n}}\n')
    assert swift_literal_value(swift) == (hashes, data.decode("utf-8"))
