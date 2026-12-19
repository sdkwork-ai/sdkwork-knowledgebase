# Module Skills

Agent skills in this module live under `skills/<skill-name>/`. Each follows
`AGENT_SKILLS_SPEC.md` and, when executable, `SKILL_CAPABILITY_PROTOCOL_SPEC.md`.

| Skill | Use when | Path |
|---|---|---|
| `knowledge-base-search` | Use when the user asks to search or retrieve relevant passages from one or more knowledge bases, with citations. | `knowledge-base-search/SKILL.md` |
| `knowledge-article-writing` | Use when the user asks to write or save a Markdown article, or create or update a wiki concept page, in a knowledge base. | `knowledge-article-writing/SKILL.md` |

Verify from the repository root:

```bash
node ../sdkwork-specs/tools/check-agent-skills.mjs --root .
```
