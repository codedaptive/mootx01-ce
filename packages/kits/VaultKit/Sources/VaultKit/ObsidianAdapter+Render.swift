import Foundation

extension ObsidianAdapter {
    /// Render one note to its on-disk Markdown text.
    ///
    /// In OKF mode (`pureObsidianLinks = false`):
    /// - A `type:` frontmatter key is injected, derived from `NoteIR.kind`.
    /// - A `tags: [a, b, c]` frontmatter key is injected when the note has tags.
    /// - Relationship links are rendered as standard markdown `[alias](relpath.md)`,
    ///   resolved relative to the note's own folder using `keyByName`.
    ///   If a target cannot be resolved, the fallback is `[target](slug.md)`.
    ///
    /// In pure-Obsidian mode (`pureObsidianLinks = true`):
    /// - Links are rendered as `[[Target]]` / `[[Target|Alias]]`.
    ///
    /// In both modes `type:` and frontmatter `tags:` are emitted so both OKF
    /// consumers and Obsidian can read them.
    ///
    /// A vault-origin note already carries its wikilink/tag markup in the body,
    /// so nothing is duplicated and the round-trip stays exact.
    static func render(_ note: NoteIR, pureObsidianLinks: Bool, keyByName: [String: String] = [:]) -> String {
        // Merge the note's own frontmatter with OKF-required injected keys.
        // Build the merged map here, then emit it sorted so the output is
        // deterministic regardless of insertion order.
        var fm = note.frontmatter

        // OKF required field: `type:`. Derived deterministically from NoteIR.kind.
        // Existing frontmatter `type:` is preserved when the producer already set it;
        // the OKF-derived value fills the gap when it is absent.
        if fm["type"] == nil {
            fm["type"] = ObsidianAdapter.okfType(from: note.kind)
        }

        // Frontmatter tags array — OKF idiom and harmless to Obsidian.
        // Emitted in addition to any inline #tag tokens in the body; both are
        // valid in Obsidian and OKF consumers read the frontmatter form.
        if !note.tags.isEmpty && fm["tags"] == nil {
            // OKF/Obsidian YAML list form: `[a, b, c]`.
            fm["tags"] = "[\(note.tags.joined(separator: ", "))]"
        }

        var out = ""
        if !fm.isEmpty {
            out += "---\n"
            // Sorted keys for deterministic output. Values are YAML-quoted to
            // prevent injection: a room/wing name containing '\nmoot_id: evil'
            // would forge an additional structural frontmatter key if emitted
            // raw. yamlScalarQuote wraps unsafe values in double-quoted scalars
            // so every value is contained to its own key — attacker-influenced
            // strings cannot escape their field boundary.
            for key in fm.keys.sorted() {
                out += "\(key): \(ObsidianAdapter.yamlScalarQuote(fm[key]!))\n"
            }
            out += "---\n"
        }

        var body = note.flattenedBody

        // Determine which links are missing from the body. Vault-origin notes already
        // carry their links in the body; estate-origin links (in `links`, not in the
        // body) are appended in the form the mode requires.
        let missingLinks: [WikiLink]
        if pureObsidianLinks {
            // Wikilink mode: check for [[raw]] tokens in body.
            missingLinks = note.links.filter { !body.contains("[[\($0.raw)]]") }
        } else {
            // A link already in the body, as a wikilink or as its standard-md target, is
            // not appended again. Wikilinks left in the body parse back via parseAllLinks.
            missingLinks = note.links.filter { link in
                let wikiPresent = body.contains("[[\(link.raw)]]")
                let mdTarget = resolveStandardMDLink(from: note.stableSourceKey, link: link, keyByName: keyByName)
                let mdPresent = body.contains(mdTarget)
                return !wikiPresent && !mdPresent
            }
        }

        if !missingLinks.isEmpty {
            out += body
            body = "" // consumed
            out += "\n\n"
            let renderedLinks = missingLinks.map { link in
                renderLink(link, pureObsidianLinks: pureObsidianLinks, sourceKey: note.stableSourceKey, keyByName: keyByName)
            }
            out += renderedLinks.joined(separator: " ")
            let missingTags = note.tags.filter { !out.contains("#\($0)") }
            if !missingTags.isEmpty {
                out += "\n\n" + missingTags.map { "#\($0)" }.joined(separator: " ")
            }
            return out
        }

        // No missing links to append; still append any tags missing from the body.
        out += body
        let missingTags = note.tags.filter { !body.contains("#\($0)") }
        if !missingTags.isEmpty {
            out += "\n\n" + missingTags.map { "#\($0)" }.joined(separator: " ")
        }
        return out
    }

    /// Render a single WikiLink as either a wikilink or a standard-md link.
    private static func renderLink(
        _ link: WikiLink,
        pureObsidianLinks: Bool,
        sourceKey: String,
        keyByName: [String: String]
    ) -> String {
        if pureObsidianLinks {
            return "[[\(link.raw)]]"
        }
        // OKF mode: standard markdown link.
        let label = link.alias ?? link.target
        let path = resolveStandardMDLink(from: sourceKey, link: link, keyByName: keyByName)
        return "[\(label)](\(path))"
    }
}
