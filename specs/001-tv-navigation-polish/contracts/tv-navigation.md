# TV navigation interaction contract

- Shelf Left and Right move to the previous and next primary card if one exists. At the left edge, the navigation rail remains reachable.
- Shelf Up and Down move to the next appropriate row in that direction. Prefer the closest aligned card and reveal its full title. From the first actionable row, keep the playback bar reachable. Empty rows leave no focus targets.
- Opening a detail page or player remembers the originating card. Back restores its scope and target. If the card vanished, use the nearest available card on that shelf, then another visible action.
- OK activates the sole focused control. Text metadata has no separate browse target. An overflow menu retains an explicit route with a way back to the card.
- A selected tab has a persistent marker. The focused control uses the TV focus highlight. When both apply to one control, the focus highlight remains immediately legible.
- Focus and scrolling remain usable when recently played changes or chart data loads. TV Home presents Recommendations, Recently played, and Trending in a stable order. Moods remain reachable in Explore.
