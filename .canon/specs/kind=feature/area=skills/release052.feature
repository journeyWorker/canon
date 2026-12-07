Feature: skills release052
  # canon: {"schema":1,"at":"2026-12-07T08:53:22Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}

  # canon: {"schema":1,"at":"2026-12-07T08:53:22Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F4
  @skills.release052.13
  Scenario: Install, init and migrate write one copy through a provider's skills link and record the link, and a link replaced by a directory keeps what was written
    Given .claude/skills linking to ../.agents/skills and skills.providers [claude, omp]
    When skills-install runs twice, skills-check runs, canon init and migrate run in the same layout, and the link is then replaced by a directory and skills-install runs
    Then the install exits 0 and writes one copy under .agents/skills/canon/, the lock's files keys are real paths and its links is [{provider: claude, path: .claude/skills, target: .agents/skills}], skills-check is clean, the second install writes nothing, init exits 0, a lock with no link is byte for byte 0.51's, and after the replacement .claude/skills/canon/ is written and the files under the old target are kept in retained_files

  # canon: {"schema":1,"at":"2026-12-07T08:54:00Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52.F4
  @skills.release052.14
  Scenario: A leaf link, a link out of the repository and a link to another directory are SKILLS_TARGET_INVALID and nothing is written
    Given a .claude/skills/canon/SKILL.md that is a link, a .claude/skills linking outside the repository, and a .claude/skills linking to docs/skills
    When skills-install, canon init and canon migrate run
    Then each is SKILLS_TARGET_INVALID with refused true and exit 2 and the reason SYMLINK_LEAF, SYMLINK_OUTSIDE or SYMLINK_UNMANAGED, init after writing canon.yaml is INIT_INCOMPLETE with the reason SKILLS_TARGET_INVALID, and no file is made or changed
