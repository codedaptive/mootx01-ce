/// Re-ingest text for `sourceS`. Different text gives different content-addressed
/// chunk ids, so the re-ingested chunks are new rows, not first-write-wins
/// no-ops against the scrubbed ones.
public let textSReingested = """
    Lighthouse keepers logged every passing schooner. \
    Foghorns sounded through the long winter nights.
    """
