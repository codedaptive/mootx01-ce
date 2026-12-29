class StorageError(Exception):
    def __init__(self, case: str, message: str, version: int | None = None):
        super().__init__(f"{case}: {message}")
        self.case = case
        self.message = message
        self.version = version
