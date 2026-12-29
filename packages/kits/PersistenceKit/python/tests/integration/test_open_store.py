import pytest
import persistencekit


@pytest.mark.parametrize("ciphertext", [False, True], ids=["new-store", "ciphertext"])
def test_open_store(tmp_path, program, ciphertext):
    path = tmp_path / "store.sqlite"
    if ciphertext:
        path.write_bytes(bytes([0xA5]) * 4096)
        with pytest.raises(persistencekit.StorageError) as caught:
            persistencekit.open_store(path, program=program)
        assert caught.value.case == "InvalidConfiguration"
        assert caught.value.message
    else:
        assert persistencekit.open_store(path, program=program) is None
        assert path.is_file()
