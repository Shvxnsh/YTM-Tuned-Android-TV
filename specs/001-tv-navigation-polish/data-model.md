# State model

Use the existing TV focus and feed types. These are conceptual fields for implementation, with no storage migration.

| Entity field | Meaning and constraint |
| --- | --- |
| **BrowseCard.identity** | Stable within a shelf. Distinguish repeated tracks using the identities the parent shelf already provides where available. |
| **BrowseCard.primaryAction** | Exactly one primary activation per visible card. Labels are associated with that action. |
| **SavedFocus.shelfIdentity** | Shelf identity in the active browsing scope. |
| **SavedFocus.cardIdentity** | Last actionable card, optional when the scope has no cards. A missing identity falls back using the TV interaction contract. |
| **HomeShelf.kind** | Recommendations, recently played, or trending. Their order is fixed. Each has a usable fallback. |
| **HomeShelf.items** | Ordered cards. The first recommendation uses a public pick or a recent-track radio. Feed refresh preserves the focused card where its identity exists. |
| **LocalPlay.track** | Track metadata needed to replay the song and build a mix. Newest first, deduplicated by track identity and capped at 20. Clears locally on request. |
| **LocalPlay.generation** | Session-only playback generation guard. It records a successfully started generation once and survives an in-session history clear. |
