"""The memory root and the client-side size cap, read together by the handler and its helpers."""

MEMORIES_ROOT = "/memories"
# Mirrors the server cap (MemoryToolAdapter.swift maxFileSize, memory_adapter.rs
# MAX_FILE_SIZE), counted in UTF-8 bytes. The client preflights text added by
# create, str_replace and insert; the server checks the resulting content.
MAX_FILE_SIZE = 100 * 1024
