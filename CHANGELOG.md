# Changelog

## [8.0.1](https://github.com/jdx/usage/compare/v8.0.0..v8.0.1) - 2026-12-31

### 🛡️ Security

- **(agents)** make .claude/skills a link to .agents/skills by [@jdx](https://github.com/jdx) in [#1762](https://github.com/jdx/usage/pull/1762)
- **(deps)** update mise tools to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1769](https://github.com/jdx/usage/pull/1769)

### 🔍 Other Changes

- **(release)** sign in to Claude without a stored API key by [@jdx](https://github.com/jdx) in [#1761](https://github.com/jdx/usage/pull/1761)
- mail when a docs deploy fails by [@jdx](https://github.com/jdx) in [#1764](https://github.com/jdx/usage/pull/1764)
- update facteur to v0.1.0 by [@jdx](https://github.com/jdx) in [#1765](https://github.com/jdx/usage/pull/1765)
- remove the draft-limit workflow by [@jdx](https://github.com/jdx) in [#1766](https://github.com/jdx/usage/pull/1766)

### 📦️ Dependency Updates

- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1768](https://github.com/jdx/usage/pull/1768)
- update dependency effect to v4.2.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1767](https://github.com/jdx/usage/pull/1767)
- update module github.com/urfave/cli/v3 to v3.16.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1770](https://github.com/jdx/usage/pull/1770)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1771](https://github.com/jdx/usage/pull/1771)
- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1772](https://github.com/jdx/usage/pull/1772)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1773](https://github.com/jdx/usage/pull/1773)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1775](https://github.com/jdx/usage/pull/1775)

## [8.0.0](https://github.com/jdx/usage/compare/v7.8.0..v8.0.0) - 2026-12-29

### 🚀 Features

- **(config)** **breaking** add Format::Kdl and remove FileLayer::as_kdl by [@jdx](https://github.com/jdx) in [#1751](https://github.com/jdx/usage/pull/1751)
- **(go)** **breaking** return Result from go::generate by [@jdx](https://github.com/jdx) in [#1753](https://github.com/jdx/usage/pull/1753)
- **(usage-rs)** **breaking** send Completion::run install report to stderr by [@jdx](https://github.com/jdx) in [#1752](https://github.com/jdx/usage/pull/1752)

### 🚜 Refactor

- **(argv)** **breaking** remove BindingType and Flag::binding_type by [@jdx](https://github.com/jdx) in [#1756](https://github.com/jdx/usage/pull/1756)
- **(argv)** **breaking** compact flag and arg tables with string-table spans by [@jdx](https://github.com/jdx) in [#1759](https://github.com/jdx/usage/pull/1759)
- **(lib)** **breaking** replace optional miette feature with jdx-err by [@jdx](https://github.com/jdx) in [#1750](https://github.com/jdx/usage/pull/1750)

### ⚡ Performance

- **(argv)** **breaking** borrow Clause in Event::ClauseSeparator and &'static Palette in help::Style by [@jdx](https://github.com/jdx) in [#1755](https://github.com/jdx/usage/pull/1755)
- **(argv)** **breaking** specialize Parser at compile time with const feature flags by [@jdx](https://github.com/jdx) in [#1757](https://github.com/jdx/usage/pull/1757)
- **(lib)** **breaking** share Arc<SpecCommand> in ParseOutput by [@jdx](https://github.com/jdx) in [#1754](https://github.com/jdx/usage/pull/1754)

## [7.8.0](https://github.com/jdx/usage/compare/v7.7.0..v7.8.0) - 2026-12-26

### 🚀 Features

- **(lint)** check the commands docs show with --docs by [@jdx](https://github.com/jdx) in [#1747](https://github.com/jdx/usage/pull/1747)

### 🐛 Bug Fixes

- **(lib)** pass require_equals flag values as --flag=value in generated SDKs by [@jdx](https://github.com/jdx) in [#1731](https://github.com/jdx/usage/pull/1731)
- **(lib)** send negation-only flags only when false in generated SDKs by [@jdx](https://github.com/jdx) in [#1732](https://github.com/jdx/usage/pull/1732)

### 📚 Documentation

- ask for a 👍 instead of a comment on other people's reports by [@jdx](https://github.com/jdx) in [#1735](https://github.com/jdx/usage/pull/1735)
- tell agents to end fix replies with a 👍 request by [@jdx](https://github.com/jdx) in [#1742](https://github.com/jdx/usage/pull/1742)

### 🛡️ Security

- **(deps)** update dependency gh to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1738](https://github.com/jdx/usage/pull/1738)

### 🔍 Other Changes

- ask for a 👍 instead of a write-up in fix comments by [@jdx](https://github.com/jdx) in [#1734](https://github.com/jdx/usage/pull/1734)
- find the release PR by branch and keep it labelled by [@jdx](https://github.com/jdx) in [#1743](https://github.com/jdx/usage/pull/1743)
- cancel a pull request's perf measurement once it is merged or closed by [@jdx](https://github.com/jdx) in [#1748](https://github.com/jdx/usage/pull/1748)
- compare instruction counts measured in the same environment by [@jdx](https://github.com/jdx) in [#1749](https://github.com/jdx/usage/pull/1749)

### 📦️ Dependency Updates

- update rust crate expr-lang to v2.1.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1736](https://github.com/jdx/usage/pull/1736)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1737](https://github.com/jdx/usage/pull/1737)
- update module github.com/urfave/cli/v3 to v3.15.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1739](https://github.com/jdx/usage/pull/1739)
- update rust crate itertools to 0.16 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1740](https://github.com/jdx/usage/pull/1740)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1741](https://github.com/jdx/usage/pull/1741)
- update dependency typescript to v7.1.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1744](https://github.com/jdx/usage/pull/1744)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1745](https://github.com/jdx/usage/pull/1745)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1746](https://github.com/jdx/usage/pull/1746)

## [7.7.0](https://github.com/jdx/usage/compare/v7.6.1..v7.7.0) - 2026-12-20

### 🚀 Features

- **(config)** support multi-path find-up and file declarations by [@jdx](https://github.com/jdx) in [#1729](https://github.com/jdx/usage/pull/1729)

### 🛡️ Security

- replace jactionlint with arbitre by [@jdx](https://github.com/jdx) in [#1725](https://github.com/jdx/usage/pull/1725)

### 🔍 Other Changes

- use the hk arbitre builtin by [@jdx](https://github.com/jdx) in [#1727](https://github.com/jdx/usage/pull/1727)

### 📦️ Dependency Updates

- bump mbx to 2.4.0 by [@jdx](https://github.com/jdx) in [#1728](https://github.com/jdx/usage/pull/1728)

## [7.6.1](https://github.com/jdx/usage/compare/v7.6.0..v7.6.1) - 2026-12-18

### 🛡️ Security

- **(deps)** update dependency effect to v4.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1708](https://github.com/jdx/usage/pull/1708)
- **(deps)** update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1709](https://github.com/jdx/usage/pull/1709)
- **(deps)** update mise tools to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1710](https://github.com/jdx/usage/pull/1710)
- **(deps)** update module github.com/expr-lang/expr to v1.18.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1723](https://github.com/jdx/usage/pull/1723)

### 🔍 Other Changes

- **(ci)** update mbx action to v1.10.0 so empty cache volumes restore from the GitHub cache by [@jdx](https://github.com/jdx) in [#1715](https://github.com/jdx/usage/pull/1715)
- **(ci)** make the completion publish smoke check pipefail-safe by [@jdx](https://github.com/jdx) in [#1713](https://github.com/jdx/usage/pull/1713)
- check daily for a week-old release to follow by [@jdx](https://github.com/jdx) in [#1718](https://github.com/jdx/usage/pull/1718)

### 📦️ Dependency Updates

- update ubuntu:26.04 docker digest to a8417de by [@renovate[bot]](https://github.com/renovate[bot]) in [#1714](https://github.com/jdx/usage/pull/1714)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1711](https://github.com/jdx/usage/pull/1711)
- bump mbx to 2.1.0 by [@jdx](https://github.com/jdx) in [#1716](https://github.com/jdx/usage/pull/1716)
- bump mbx to 2.2.0 by [@jdx](https://github.com/jdx) in [#1717](https://github.com/jdx/usage/pull/1717)
- update npm packages by [@renovate[bot]](https://github.com/renovate[bot]) in [#1720](https://github.com/jdx/usage/pull/1720)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1721](https://github.com/jdx/usage/pull/1721)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1719](https://github.com/jdx/usage/pull/1719)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1722](https://github.com/jdx/usage/pull/1722)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1724](https://github.com/jdx/usage/pull/1724)

## [7.6.0](https://github.com/jdx/usage/compare/v7.5.0..v7.6.0) - 2026-12-07

### 🚀 Features

- **(lib)** read KDL config files in usage-config by [@jdx](https://github.com/jdx) in [#1705](https://github.com/jdx/usage/pull/1705)

### 🐛 Bug Fixes

- **(complete)** complete paths after ~ and $VAR, and hidden file names by [@jdx](https://github.com/jdx) in [#1692](https://github.com/jdx/usage/pull/1692)

### 🛡️ Security

- **(agents)** stop requiring review before AI-assisted content is posted by [@jdx](https://github.com/jdx) in [#1702](https://github.com/jdx/usage/pull/1702)
- **(deps)** update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1696](https://github.com/jdx/usage/pull/1696)
- **(deps)** update module github.com/expr-lang/expr to v1.18.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1697](https://github.com/jdx/usage/pull/1697)

### 🔍 Other Changes

- link discussions on push to main so merged pull requests update them again by [@jdx](https://github.com/jdx) in [#1699](https://github.com/jdx/usage/pull/1699)
- cache the test job with the mbx action instead of rust-cache by [@jdx](https://github.com/jdx) in [#1703](https://github.com/jdx/usage/pull/1703)

### 📦️ Dependency Updates

- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1695](https://github.com/jdx/usage/pull/1695)
- update npm packages by [@renovate[bot]](https://github.com/renovate[bot]) in [#1694](https://github.com/jdx/usage/pull/1694)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1698](https://github.com/jdx/usage/pull/1698)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1700](https://github.com/jdx/usage/pull/1700)
- bump mbx to 2.0.0 by [@jdx](https://github.com/jdx) in [#1701](https://github.com/jdx/usage/pull/1701)
- update serde_json to 1.0.157 for RUSTSEC-2026-0649 and -0650 by [@jdx](https://github.com/jdx) in [#1706](https://github.com/jdx/usage/pull/1706)

## [7.5.0](https://github.com/jdx/usage/compare/v7.4.1..v7.5.0) - 2026-11-30

### 🚀 Features

- **(spec)** declare environment variables a command reads with an env node by [@jdx](https://github.com/jdx) in [#1689](https://github.com/jdx/usage/pull/1689)

### 🐛 Bug Fixes

- **(complete)** offer flags instead of files when no positional is left by [@jdx](https://github.com/jdx) in [#1681](https://github.com/jdx/usage/pull/1681)

### ⚡ Performance

- **(spec)** load large specs faster by not copying global flags into every command by [@jdx](https://github.com/jdx) in [#1683](https://github.com/jdx/usage/pull/1683)
- **(spec)** parse KDL specs about 3x faster by not allocating on backtracking by [@jdx](https://github.com/jdx) in [#1684](https://github.com/jdx/usage/pull/1684)

### 🔍 Other Changes

- **(release)** stop crediting @jdx in release notes and show commit coverage by [@jdx](https://github.com/jdx) in [#1685](https://github.com/jdx/usage/pull/1685)
- **(release)** warn instead of failing when the coverage report cannot be added by [@jdx](https://github.com/jdx) in [#1686](https://github.com/jdx/usage/pull/1686)
- use jdx/workflows link-discussions by [@claude](https://github.com/claude) in [ea87f3e](https://github.com/jdx/usage/commit/ea87f3eac2fe94c13c89efbec176384124f06382)
- add caller concurrency to link-discussions by [@claude](https://github.com/claude) in [6ffc0e5](https://github.com/jdx/usage/commit/6ffc0e5f9ec8ca5a11a9d9d8ebd2b58c68732e7f)
- add GitHub Actions workflow lockfile by [@claude](https://github.com/claude) in [9907696](https://github.com/jdx/usage/commit/9907696fcc1ec877ea75660d7f9defbd3cb3001a)
- set up Entire graph, brain and search for agents by [@jdx](https://github.com/jdx) in [#1682](https://github.com/jdx/usage/pull/1682)
- remove jouet by [@jdx](https://github.com/jdx) in [#1687](https://github.com/jdx/usage/pull/1687)
- load hk config from hk: modules and bump hk to 2.15.0 by [@jdx](https://github.com/jdx) in [#1690](https://github.com/jdx/usage/pull/1690)

### 📦️ Dependency Updates

- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1675](https://github.com/jdx/usage/pull/1675)
- update jdx/mise-action action to v5.2.10 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1674](https://github.com/jdx/usage/pull/1674)
- update ubuntu:26.04 docker digest to d66b366 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1673](https://github.com/jdx/usage/pull/1673)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1676](https://github.com/jdx/usage/pull/1676)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1678](https://github.com/jdx/usage/pull/1678)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1680](https://github.com/jdx/usage/pull/1680)
- update jdx/renovate-config workflows to v1.2.1 by jdx in [419fb4b](https://github.com/jdx/usage/commit/419fb4bd11ffa9ac94c432b2ee00628922febe1e)

### New Contributors

- @claude made their first contribution
- @ made their first contribution

## [7.4.1](https://github.com/jdx/usage/compare/v7.4.0..v7.4.1) - 2026-11-23

### 🐛 Bug Fixes

- **(fish)** keep backslashes in run= commands of embedded completion specs by [@jdx](https://github.com/jdx) in [#1659](https://github.com/jdx/usage/pull/1659)
- **(powershell)** offer subcommands instead of files after a trailing space by [@jdx](https://github.com/jdx) in [#1672](https://github.com/jdx/usage/pull/1672)
- **(spec)** emit valid kdl choices from cobra by [@jdx](https://github.com/jdx) in [#1670](https://github.com/jdx/usage/pull/1670)

### 🛡️ Security

- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1663](https://github.com/jdx/usage/pull/1663)

### 🔍 Other Changes

- **(entire)** remove trail runners by [@jdx](https://github.com/jdx) in [a5dc9df](https://github.com/jdx/usage/commit/a5dc9df6b77f01ab245a311a48c1b6c40cfc518d)
- fix the clippy lints that fail lint on main by [@jdx](https://github.com/jdx) in [#1666](https://github.com/jdx/usage/pull/1666)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1665](https://github.com/jdx/usage/pull/1665)
- update dependency effect to v4.1.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1661](https://github.com/jdx/usage/pull/1661)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1667](https://github.com/jdx/usage/pull/1667)
- update module github.com/spf13/pflag to v1.1.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1664](https://github.com/jdx/usage/pull/1664)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1662](https://github.com/jdx/usage/pull/1662)
- update jdx/mise-action action to v5.2.8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1668](https://github.com/jdx/usage/pull/1668)

## [7.4.0](https://github.com/jdx/usage/compare/v7.3.0..v7.4.0) - 2026-11-13

### 🚀 Features

- **(derive)** add rename_all_keys to derive(Config) keys by [@jdx](https://github.com/jdx) in [#1633](https://github.com/jdx/usage/pull/1633)
- **(lib)** label the completion install flags with their effects by [@jdx](https://github.com/jdx) in [#1627](https://github.com/jdx/usage/pull/1627)
- **(lib)** keep stdout for the script in the shared completion subcommand by [@jdx](https://github.com/jdx) in [#1629](https://github.com/jdx/usage/pull/1629)
- **(lint)** add --quiet to print only findings by [@jdx](https://github.com/jdx) in [#1640](https://github.com/jdx/usage/pull/1640)

### 🐛 Bug Fixes

- **(cli)** let the script's spec decide whether -h asks for help by [@jdx](https://github.com/jdx) in [#1637](https://github.com/jdx/usage/pull/1637)
- **(cli)** report a shell or interpreter that cannot be started under qemu-user by [@jdx](https://github.com/jdx) in [#1653](https://github.com/jdx/usage/pull/1653)
- **(complete)** keep root subcommands and flags with default_subcommand_on_empty by [@jdx](https://github.com/jdx) in [#1631](https://github.com/jdx/usage/pull/1631)
- **(complete)** insert bash `--flag=value` once and put the trailing space only after finished candidates by [@jdx](https://github.com/jdx) in [#1644](https://github.com/jdx/usage/pull/1644)
- **(parse)** enforce a parent flag's required, requires and conflicts under a subcommand by [@jdx](https://github.com/jdx) in [#1635](https://github.com/jdx/usage/pull/1635)
- **(parse)** answer the help subcommand where the page lists it by [@jdx](https://github.com/jdx) in [#1639](https://github.com/jdx/usage/pull/1639)

### 📚 Documentation

- add kongusage to the integrations page by [@jdx](https://github.com/jdx) in [#1643](https://github.com/jdx/usage/pull/1643)
- only accept bug reports from real use by [@jdx](https://github.com/jdx) in [90ff9f4](https://github.com/jdx/usage/commit/90ff9f439333b1619116389fab52e14cf2d885e9)

### 🔍 Other Changes

- email when the docs build fails on the default branch by [@jdx](https://github.com/jdx) in [#1654](https://github.com/jdx/usage/pull/1654)
- bring the docs-failure email workflow up to date by [@jdx](https://github.com/jdx) in [#1655](https://github.com/jdx/usage/pull/1655)

### 📦️ Dependency Updates

- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1646](https://github.com/jdx/usage/pull/1646)
- update dependency effect to v4.1.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1645](https://github.com/jdx/usage/pull/1645)
- update rust crate winnow to v1.0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1647](https://github.com/jdx/usage/pull/1647)
- update module github.com/alecthomas/kong to v1.17.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1649](https://github.com/jdx/usage/pull/1649)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1650](https://github.com/jdx/usage/pull/1650)
- update dependency hk to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1648](https://github.com/jdx/usage/pull/1648)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1652](https://github.com/jdx/usage/pull/1652)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1656](https://github.com/jdx/usage/pull/1656)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1657](https://github.com/jdx/usage/pull/1657)

## [7.3.0](https://github.com/jdx/usage/compare/v7.2.0..v7.3.0) - 2026-11-06

### 🚀 Features

- **(lib)** add a shared completion subcommand to usage-rs by [@jdx](https://github.com/jdx) in [#1624](https://github.com/jdx/usage/pull/1624)

### 🛡️ Security

- **(deps)** update apple-actions/import-codesign-certs action to v7.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1625](https://github.com/jdx/usage/pull/1625)

### 🔍 Other Changes

- release weekly instead of daily by [@jdx](https://github.com/jdx) in [#1615](https://github.com/jdx/usage/pull/1615)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1622](https://github.com/jdx/usage/pull/1622)
- update ubuntu:26.04 docker digest to 6a06111 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1618](https://github.com/jdx/usage/pull/1618)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1619](https://github.com/jdx/usage/pull/1619)
- update npm packages by [@renovate[bot]](https://github.com/renovate[bot]) in [#1620](https://github.com/jdx/usage/pull/1620)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1626](https://github.com/jdx/usage/pull/1626)

## [7.2.0](https://github.com/jdx/usage/compare/v7.1.5..v7.2.0) - 2026-11-03

### 🚀 Features

- **(go)** refuse undeclared environment variables in generated parsers by [@jdx](https://github.com/jdx) in [#1612](https://github.com/jdx/usage/pull/1612)
- **(spec)** let a flag with setting declare its setting by [@jdx](https://github.com/jdx) in [#1610](https://github.com/jdx/usage/pull/1610)
- **(spec)** refuse unknown environment variables under an application prefix by [@jdx](https://github.com/jdx) in [#1609](https://github.com/jdx/usage/pull/1609)

### 🐛 Bug Fixes

- **(complete)** offer --help and --version when completing flags by [@jdx](https://github.com/jdx) in [#1605](https://github.com/jdx/usage/pull/1605)
- **(spec)** let a flag inside a clause set its setting by [@jdx](https://github.com/jdx) in [#1611](https://github.com/jdx/usage/pull/1611)

### 📚 Documentation

- **(contributing)** remove the AI reply restriction by [@jdx](https://github.com/jdx) in [#1602](https://github.com/jdx/usage/pull/1602)

### 🔍 Other Changes

- set up jouet for agents by [@jdx](https://github.com/jdx) in [#1603](https://github.com/jdx/usage/pull/1603)

## [7.1.5](https://github.com/jdx/usage/compare/v7.1.4..v7.1.5) - 2026-10-31

### 🐛 Bug Fixes

- **(spec)** reject several targets in a relationship property by [@jdx](https://github.com/jdx) in [#1599](https://github.com/jdx/usage/pull/1599)

### 🔍 Other Changes

- add Entire's StopFailure hook for Claude Code by [@jdx](https://github.com/jdx) in [#1601](https://github.com/jdx/usage/pull/1601)

## [7.1.4](https://github.com/jdx/usage/compare/v7.1.3..v7.1.4) - 2026-10-30

### 🐛 Bug Fixes

- **(cli)** quote cobra defaults that KDL reads as booleans or numbers by [@jdx](https://github.com/jdx) in [#1595](https://github.com/jdx/usage/pull/1595)
- **(lib)** read a mounted script's spec despite a rejected env value, and name the failing mount by [@jdx](https://github.com/jdx) in [#1591](https://github.com/jdx/usage/pull/1591)

### 🛡️ Security

- **(deps)** update jdx/packslip action to v1.11.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1597](https://github.com/jdx/usage/pull/1597)

### 📦️ Dependency Updates

- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1585](https://github.com/jdx/usage/pull/1585)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1586](https://github.com/jdx/usage/pull/1586)
- update dependency @types/node to v26 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1587](https://github.com/jdx/usage/pull/1587)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1588](https://github.com/jdx/usage/pull/1588)
- update mise tools to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1592](https://github.com/jdx/usage/pull/1592)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1593](https://github.com/jdx/usage/pull/1593)
- update dependency effect to v4.0.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1596](https://github.com/jdx/usage/pull/1596)

## [7.1.3](https://github.com/jdx/usage/compare/v7.1.2..v7.1.3) - 2026-10-25

### 🐛 Bug Fixes

- **(cli)** order command help sections by display_order by [@jdx](https://github.com/jdx) in [#1583](https://github.com/jdx/usage/pull/1583)

## [7.1.2](https://github.com/jdx/usage/compare/v7.1.1..v7.1.2) - 2026-10-23

### 🐛 Bug Fixes

- **(complete)** treat completion candidates as text and keep top-level completers out of mounts by [@jdx](https://github.com/jdx) in [#1581](https://github.com/jdx/usage/pull/1581)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1578](https://github.com/jdx/usage/pull/1578)
- update jdx/packslip action to v1.8.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1580](https://github.com/jdx/usage/pull/1580)

## [7.1.1](https://github.com/jdx/usage/compare/v7.1.0..v7.1.1) - 2026-10-22

### 🐛 Bug Fixes

- **(complete)** stop nushell 0.116 deprecation warning in generated completer by [@jdx](https://github.com/jdx) in [#1570](https://github.com/jdx/usage/pull/1570)

### 🛡️ Security

- **(deps)** update communique, hk, mr-boxington in mise.lock by [@jdx](https://github.com/jdx) in [#1572](https://github.com/jdx/usage/pull/1572)

### 📦️ Dependency Updates

- update dependency @types/node to v24.19.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1575](https://github.com/jdx/usage/pull/1575)
- update dependency go to v1.27.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1573](https://github.com/jdx/usage/pull/1573)
- update dependency typescript to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1576](https://github.com/jdx/usage/pull/1576)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1577](https://github.com/jdx/usage/pull/1577)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1574](https://github.com/jdx/usage/pull/1574)

## [7.1.0](https://github.com/jdx/usage/compare/v7.0.2..v7.1.0) - 2026-10-19

### 🚀 Features

- **(spec)** add Effect v4 CLI exporter by [@jdx](https://github.com/jdx) in [#1564](https://github.com/jdx/usage/pull/1564)

### 🐛 Bug Fixes

- **(bash)** escape completion candidates so the command receives them as offered by [@jdx](https://github.com/jdx) in [#1566](https://github.com/jdx/usage/pull/1566)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1567](https://github.com/jdx/usage/pull/1567)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1568](https://github.com/jdx/usage/pull/1568)

## [7.0.2](https://github.com/jdx/usage/compare/v7.0.1..v7.0.2) - 2026-10-16

### 🐛 Bug Fixes

- **(complete)** read .<script>.usage.kdl sidecar when completing scripts by [@jdx](https://github.com/jdx) in [#1558](https://github.com/jdx/usage/pull/1558)
- **(complete)** show help for short flag completions by [@Ehsan-hash](https://github.com/Ehsan-hash) in [#1561](https://github.com/jdx/usage/pull/1561)

### 🛡️ Security

- replace prettier with oxfmt by [@jdx](https://github.com/jdx) in [#1560](https://github.com/jdx/usage/pull/1560)

### 🔍 Other Changes

- **(release)** shorten minimum release age to 2 days by [@jdx](https://github.com/jdx) in [52b1b78](https://github.com/jdx/usage/commit/52b1b7874590f2e6d5becaa86d0395647dce7991)
- pin perf-runner image by tag and stop automerging it by [@jdx](https://github.com/jdx) in [#1562](https://github.com/jdx/usage/pull/1562)

### New Contributors

- @Ehsan-hash made their first contribution in [#1561](https://github.com/jdx/usage/pull/1561)

## [7.0.1](https://github.com/jdx/usage/compare/v7.0.0..v7.0.1) - 2026-10-14

### 📚 Documentation

- replace V7.md with V8.md for pending breaking changes by [@jdx](https://github.com/jdx) in [#1550](https://github.com/jdx/usage/pull/1550)

### ⚡ Performance

- **(complete)** shrink completion splitting and error suggestions by [@jdx](https://github.com/jdx) in [#1554](https://github.com/jdx/usage/pull/1554)
- **(lib)** shrink the help, completion and error rendering code in usage-argv by [@jdx](https://github.com/jdx) in [#1551](https://github.com/jdx/usage/pull/1551)
- **(lib)** shrink the help renderer further by outlining wrapping, slicing and searching by [@jdx](https://github.com/jdx) in [#1553](https://github.com/jdx/usage/pull/1553)

### 📦️ Dependency Updates

- bump jactionlint to 2.2.0 and mbx to 1.24.0 by [@jdx](https://github.com/jdx) in [#1549](https://github.com/jdx/usage/pull/1549)

## [7.0.0](https://github.com/jdx/usage/compare/v6.12.1..v7.0.0) - 2026-10-08

### 🚀 Features

- **(derive)** **breaking** stop reading Cargo.toml, hide table fields, remove generate fig by [@jdx](https://github.com/jdx) in [#1532](https://github.com/jdx/usage/pull/1532)

### 🔍 Other Changes

- **(ci)** update pr-closer to v1.3.0 by [@jdx](https://github.com/jdx) in [6f6b7fe](https://github.com/jdx/usage/commit/6f6b7fe01ee02db107b45e8c9f6b0ac6e2b71c69)
- **(ci)** lint workflows with jactionlint by [@jdx](https://github.com/jdx) in [#1530](https://github.com/jdx/usage/pull/1530)
- add shared release fix notifications by [@jdx](https://github.com/jdx) in [#1533](https://github.com/jdx/usage/pull/1533)

### 📦️ Dependency Updates

- update jdx/renovate-config action to v1.0.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1528](https://github.com/jdx/usage/pull/1528)

## [6.12.1](https://github.com/jdx/usage/compare/v6.12.0..v6.12.1) - 2026-10-06

### ⚡ Performance

- reduce development debug info by [@jdx](https://github.com/jdx) in [#1525](https://github.com/jdx/usage/pull/1525)

### 🧪 Testing

- **(lib)** support independently enabled optional features by [@jdx](https://github.com/jdx) in [#1513](https://github.com/jdx/usage/pull/1513)

### 🛡️ Security

- restrict AI replies on Discussions and Issues and note the instant ban by [@jdx](https://github.com/jdx) in [#1522](https://github.com/jdx/usage/pull/1522)

### 🔍 Other Changes

- **(entire)** store checkpoints in a private repository by [@jdx](https://github.com/jdx) in [190ff3e](https://github.com/jdx/usage/commit/190ff3e04f22e5138a44fb8dcdc5001282d89e3c)
- **(entire)** commit codex session hooks by [@jdx](https://github.com/jdx) in [abee1b8](https://github.com/jdx/usage/commit/abee1b863a5c98129263184f864a4681bfdf21b2)
- **(entire)** commit claude session hooks by [@jdx](https://github.com/jdx) in [364d74e](https://github.com/jdx/usage/commit/364d74ec55a7510c8164547ae50c71b76c92af99)
- **(entire)** restore lower-cost trail findings by [@jdx](https://github.com/jdx) in [2f2f991](https://github.com/jdx/usage/commit/2f2f99184b995c3843cd59179accb494eb06c203)
- limit each contributor to one open draft PR by [@jdx](https://github.com/jdx) in [#1519](https://github.com/jdx/usage/pull/1519)
- add hk pre-commit hook by [@jdx](https://github.com/jdx) in [#1523](https://github.com/jdx/usage/pull/1523)
- update pr-closer policy by [@jdx](https://github.com/jdx) in [a2608b7](https://github.com/jdx/usage/commit/a2608b7317a8ae9fa5e2b0a73ceeaf7b960e96cf)

### 📦️ Dependency Updates

- update ubuntu:26.04 docker digest to da6fc2b by [@renovate[bot]](https://github.com/renovate[bot]) in [#1514](https://github.com/jdx/usage/pull/1514)
- update jdx/renovate-config action to v1.0.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1515](https://github.com/jdx/usage/pull/1515)
- update mise tools to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1516](https://github.com/jdx/usage/pull/1516)
- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1518](https://github.com/jdx/usage/pull/1518)
- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1520](https://github.com/jdx/usage/pull/1520)
- run go mod tidy on Renovate branches by [@jdx](https://github.com/jdx) in [#1521](https://github.com/jdx/usage/pull/1521)
- update module github.com/urfave/cli/v3 to v3.13.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1517](https://github.com/jdx/usage/pull/1517)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1524](https://github.com/jdx/usage/pull/1524)
- update dependency golangci-lint to v2.14.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1526](https://github.com/jdx/usage/pull/1526)
- update jdx/mise-action action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1527](https://github.com/jdx/usage/pull/1527)

## [6.12.0](https://github.com/jdx/usage/compare/v6.11.1..v6.12.0) - 2026-09-28

### 🚀 Features

- **(cli)** publish a usage agent skill with packslip by [@jdx](https://github.com/jdx) in [#1509](https://github.com/jdx/usage/pull/1509)
- **(complete)** complete a wrapped command's arguments with its own shell completion via delegate= by [@jdx](https://github.com/jdx) in [#1498](https://github.com/jdx/usage/pull/1498)
- **(lib)** add getters that read FlagMeta, CommandMeta and ArgMeta fields wherever they live by [@jdx](https://github.com/jdx) in [#1491](https://github.com/jdx/usage/pull/1491)
- **(lib)** export the chosen subcommand to scripts as usage_cmd by [@jdx](https://github.com/jdx) in [#1505](https://github.com/jdx/usage/pull/1505)
- **(spec)** let a complete node sit inside the arg it completes by [@jdx](https://github.com/jdx) in [#1496](https://github.com/jdx/usage/pull/1496)
- **(spec)** list an arg's possible values from a command with `choices run=` by [@jdx](https://github.com/jdx) in [#1497](https://github.com/jdx/usage/pull/1497)

### 🐛 Bug Fixes

- **(bash)** complete `--flag=` values when the cursor sits after `=` by [@jdx](https://github.com/jdx) in [#1499](https://github.com/jdx/usage/pull/1499)
- **(cli)** run scripts passed to usage bash through a pipe or process substitution by [@jdx](https://github.com/jdx) in [#1494](https://github.com/jdx/usage/pull/1494)
- **(cli)** keep usage explain from running a spec's choices run= commands by [@jdx](https://github.com/jdx) in [#1503](https://github.com/jdx/usage/pull/1503)
- **(complete)** read --line=LINE in completion requests from typed completers by [@jdx](https://github.com/jdx) in [#1487](https://github.com/jdx/usage/pull/1487)
- **(complete)** show completion parse errors without garbling the prompt by [@jdx](https://github.com/jdx) in [#1495](https://github.com/jdx/usage/pull/1495)
- **(derive)** ignore closed pipes instead of panicking in generated parse() by [@jdx](https://github.com/jdx) in [#1484](https://github.com/jdx/usage/pull/1484)
- **(derive)** keep generated async dispatch from reserving stack for every command by [@jdx](https://github.com/jdx) in [#1488](https://github.com/jdx/usage/pull/1488)
- **(fish)** complete words the user has started quoting by [@jdx](https://github.com/jdx) in [#1500](https://github.com/jdx/usage/pull/1500)
- **(lib)** resolve inherited usage aliases after multiline workspace entries by [@jdx](https://github.com/jdx) in [#1507](https://github.com/jdx/usage/pull/1507)
- **(lib)** make published usage-rs tests self-contained by [@jdx](https://github.com/jdx) in [#1510](https://github.com/jdx/usage/pull/1510)
- **(zsh)** stop the completion-init handler from breaking file completion for other commands by [@jdx](https://github.com/jdx) in [#1493](https://github.com/jdx/usage/pull/1493)

### 📚 Documentation

- **(cli)** describe fig output as the legacy Fig format by [@jdx](https://github.com/jdx) in [2a1bef6](https://github.com/jdx/usage/commit/2a1bef69da3d94e4dc21d27e485bf873b4f9c892)
- clarify CLI frameworks and generators on the homepage by [@jdx](https://github.com/jdx) in [#1482](https://github.com/jdx/usage/pull/1482)

### 🛡️ Security

- remove Entire trail runners by [@jdx](https://github.com/jdx) in [#1485](https://github.com/jdx/usage/pull/1485)

### 🔍 Other Changes

- float jdx tools and aube on latest without a release-age delay by [@jdx](https://github.com/jdx) in [#1486](https://github.com/jdx/usage/pull/1486)
- run cargo-semver-checks on every published crate by [@jdx](https://github.com/jdx) in [#1490](https://github.com/jdx/usage/pull/1490)
- fail pull requests that grow the usage CLI or a derived CLI by more than 1% by [@jdx](https://github.com/jdx) in [#1492](https://github.com/jdx/usage/pull/1492)
- make the binary-size check measure the pull request's own code by [@jdx](https://github.com/jdx) in [#1501](https://github.com/jdx/usage/pull/1501)
- adopt Rust 2024 across workspace by [@jdx](https://github.com/jdx) in [#1511](https://github.com/jdx/usage/pull/1511)

### 📦️ Dependency Updates

- bump jdx/renovate-config workflows to c736149 by [@jdx](https://github.com/jdx) in [06f2f1b](https://github.com/jdx/usage/commit/06f2f1bd62faab997d0b4517af2efd41e81a25d2)
- bump jdx/renovate-config workflows to aa49efc by [@jdx](https://github.com/jdx) in [9aaedef](https://github.com/jdx/usage/commit/9aaedefb122133fae2ce17f0e038e312ca188840)
- bump jdx/renovate-config workflows to 5b46432 by [@jdx](https://github.com/jdx) in [36f8681](https://github.com/jdx/usage/commit/36f86819390832a31bf9abd1a62c8d2003a303eb)
- pin jdx/renovate-config workflows to v1.0.0 by [@jdx](https://github.com/jdx) in [a31ae2f](https://github.com/jdx/usage/commit/a31ae2f3a5055d535b87542e88fd66e3ee8aadfc)
- update communique to 1.4.2 in mise.lock by [@jdx](https://github.com/jdx) in [805396f](https://github.com/jdx/usage/commit/805396f226c38973d2c14c38613cd411e5a4a110)
- upgrade locked mise tools by [@jdx](https://github.com/jdx) in [d8b761d](https://github.com/jdx/usage/commit/d8b761d7ef7f4538a59ae1596bfeacd2852a86a9)
- update jdx/packslip action to v1.4.0 by [@jdx](https://github.com/jdx) in [#1508](https://github.com/jdx/usage/pull/1508)

## [6.11.1](https://github.com/jdx/usage/compare/v6.11.0..v6.11.1) - 2026-09-23

### 🐛 Bug Fixes

- **(help)** colour only the structure the renderer writes by [@jdx](https://github.com/jdx) in [#1480](https://github.com/jdx/usage/pull/1480)

### ⚡ Performance

- shrink the help and completion code usage-rs adds to a binary by [@jdx](https://github.com/jdx) in [#1469](https://github.com/jdx/usage/pull/1469)
- keep rarely declared flag metadata out of every flag's table by [@jdx](https://github.com/jdx) in [#1470](https://github.com/jdx/usage/pull/1470)
- write help rows through one renderer for both help pages by [@jdx](https://github.com/jdx) in [#1471](https://github.com/jdx/usage/pull/1471)
- collect coloured-help structure while the page is written by [@jdx](https://github.com/jdx) in [#1476](https://github.com/jdx/usage/pull/1476)
- shrink the per-CLI code the derive generates for binding by [@jdx](https://github.com/jdx) in [#1477](https://github.com/jdx/usage/pull/1477)
- shrink the parse-error renderer usage-rs adds to a binary by [@jdx](https://github.com/jdx) in [#1478](https://github.com/jdx/usage/pull/1478)
- shrink the shell-completion code a derived CLI carries by [@jdx](https://github.com/jdx) in [#1475](https://github.com/jdx/usage/pull/1475)
- keep rarely declared command metadata out of every command's table by [@jdx](https://github.com/jdx) in [#1472](https://github.com/jdx/usage/pull/1472)
- shrink the command and metadata tables a derive emits by [@jdx](https://github.com/jdx) in [#1474](https://github.com/jdx/usage/pull/1474)

### 🔍 Other Changes

- **(ci)** comment on a discussion when the PR implementing it merges by [@jdx](https://github.com/jdx) in [#1460](https://github.com/jdx/usage/pull/1460)

### 📦️ Dependency Updates

- update jdx/packslip action to v1.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1466](https://github.com/jdx/usage/pull/1466)
- update zizmorcore/zizmor-action action to v0.6.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1465](https://github.com/jdx/usage/pull/1465)
- update module github.com/urfave/cli/v3 to v3.12.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1467](https://github.com/jdx/usage/pull/1467)
- update aube to v2.3.0 by [@jdx](https://github.com/jdx) in [#1473](https://github.com/jdx/usage/pull/1473)

## [6.11.0](https://github.com/jdx/usage/compare/v6.10.0..v6.11.0) - 2026-09-21

### 🚀 Features

- **(parse)** select default subcommands on empty invocations by [@zeitlinger](https://github.com/zeitlinger) in [#1458](https://github.com/jdx/usage/pull/1458)
- **(spec)** put a CLI's logo on its help page by [@jdx](https://github.com/jdx) in [#1455](https://github.com/jdx/usage/pull/1455)

### 🐛 Bug Fixes

- **(cli)** lay help out at the terminal's width, colour a self-dispatched page, and space examples apart by [@jdx](https://github.com/jdx) in [#1454](https://github.com/jdx/usage/pull/1454)

### 🔍 Other Changes

- stop compiling cargo-edit and installing unused tools in CI by [@jdx](https://github.com/jdx) in [#1451](https://github.com/jdx/usage/pull/1451)
- drop OpenSSL build deps from the Cloud Agent image and fix its libicu package by [@jdx](https://github.com/jdx) in [#1452](https://github.com/jdx/usage/pull/1452)
- re-pin renovate-config reusable workflows to current main by [@jdx](https://github.com/jdx) in [f7a6aeb](https://github.com/jdx/usage/commit/f7a6aebcee06ea6fb4404dd19d255b1a77282df3)

### 📦️ Dependency Updates

- bump mr-boxington to 1.14.0 and drop the mbx fallback docs by [@jdx](https://github.com/jdx) in [#1449](https://github.com/jdx/usage/pull/1449)
- drop the stale aube macos-x64 row from mise.lock by [@jdx](https://github.com/jdx) in [#1453](https://github.com/jdx/usage/pull/1453)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1457](https://github.com/jdx/usage/pull/1457)

## [6.10.0](https://github.com/jdx/usage/compare/v6.9.1..v6.10.0) - 2026-09-19

### 🚀 Features

- **(go)** generate explicitly typed CLI fields by [@zeitlinger](https://github.com/zeitlinger) in [#1441](https://github.com/jdx/usage/pull/1441)
- **(help)** mark the default subcommand and opt in to appending its page by [@lu-zero](https://github.com/lu-zero) in [#1424](https://github.com/jdx/usage/pull/1424)
- **(parse)** render Go help and version requests by [@zeitlinger](https://github.com/zeitlinger) in [#1439](https://github.com/jdx/usage/pull/1439)
- **(spec)** expand environment variables in include paths by [@jdx](https://github.com/jdx) in [#1446](https://github.com/jdx/usage/pull/1446)

### 🐛 Bug Fixes

- **(cli)** migrate to rmcp 3.4 server config by [@jdx](https://github.com/jdx) in [#1448](https://github.com/jdx/usage/pull/1448)
- **(complete)** preserve the full Go help-topic command chain by [@zeitlinger](https://github.com/zeitlinger) in [#1440](https://github.com/jdx/usage/pull/1440)
- **(help)** drop repeated global flags from the appended default-subcommand page by [@lu-zero](https://github.com/lu-zero) in [#1436](https://github.com/jdx/usage/pull/1436)
- **(parse)** suggest `--` when a refused flag could have been a value by [@jdx](https://github.com/jdx) in [#1430](https://github.com/jdx/usage/pull/1430)
- **(parse)** return help and version requests from generated Go parsers by [@zeitlinger](https://github.com/zeitlinger) in [#1437](https://github.com/jdx/usage/pull/1437)
- **(spec)** give a string-parsed spec its source by [@jdx](https://github.com/jdx) in [#1443](https://github.com/jdx/usage/pull/1443)
- **(spec)** log include resolution at debug level by [@jdx](https://github.com/jdx) in [#1444](https://github.com/jdx/usage/pull/1444)

### 🛡️ Security

- **(deps)** update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1433](https://github.com/jdx/usage/pull/1433)
- **(deps)** update node.js to 24 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1434](https://github.com/jdx/usage/pull/1434)
- stop clipping the GitHub star count in the nav overflow menu by [@jdx](https://github.com/jdx) in [#1429](https://github.com/jdx/usage/pull/1429)
- add entire trail runners by [@jdx](https://github.com/jdx) in [#1445](https://github.com/jdx/usage/pull/1445)

### 🔍 Other Changes

- remove entire and codex agent hooks by [@jdx](https://github.com/jdx) in [5a9da44](https://github.com/jdx/usage/commit/5a9da440b3fe6d799b5903e7b04848f182c33977)
- refresh aube-lock workflow pin by [@jdx](https://github.com/jdx) in [#1447](https://github.com/jdx/usage/pull/1447)

### 📦️ Dependency Updates

- bump mbx to 1.11.1 by [@jdx](https://github.com/jdx) in [8f406f0](https://github.com/jdx/usage/commit/8f406f00d5a2d45b2cb3de5b9a7fd3eb57503c00)
- update dependency github:jdx/tak to v0.0.10 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1431](https://github.com/jdx/usage/pull/1431)
- update dependency cargo-binstall to v1.23.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1432](https://github.com/jdx/usage/pull/1432)
- update dependency hk to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1435](https://github.com/jdx/usage/pull/1435)

## [6.9.1](https://github.com/jdx/usage/compare/v6.9.0..v6.9.1) - 2026-09-14

### 🐛 Bug Fixes

- **(docs)** align benchmark section by [@jdx](https://github.com/jdx) in [1f0d82f](https://github.com/jdx/usage/commit/1f0d82f5aed3d5c83994f39f687c904bedd1db6c)
- **(parse)** keep implicit default after a default-only flag by [@lu-zero](https://github.com/lu-zero) in [#1418](https://github.com/jdx/usage/pull/1418)

### 🔍 Other Changes

- **(go)** tidy the Go modules, require Go 1.26, and run go fix by [@sahidvelji](https://github.com/sahidvelji) in [#1421](https://github.com/jdx/usage/pull/1421)
- **(go)** lint every Go module with gofumpt, golangci-lint, and go fix by [@sahidvelji](https://github.com/sahidvelji) in [#1425](https://github.com/jdx/usage/pull/1425)
- replace lefthook with hk for git hooks by [@sahidvelji](https://github.com/sahidvelji) in [#1422](https://github.com/jdx/usage/pull/1422)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1427](https://github.com/jdx/usage/pull/1427)

### New Contributors

- @sahidvelji made their first contribution in [#1425](https://github.com/jdx/usage/pull/1425)

## [6.9.0](https://github.com/jdx/usage/compare/v6.8.0..v6.9.0) - 2026-09-12

### 🚀 Features

- **(help)** allow remapping semantic colours on Style by [@lu-zero](https://github.com/lu-zero) in [#1414](https://github.com/jdx/usage/pull/1414)
- **(parse)** add opt-in default-subcommand flag routing by [@jdx](https://github.com/jdx) in [#1413](https://github.com/jdx/usage/pull/1413)
- **(parse)** parse Args without an enclosing CLI by [@jdx](https://github.com/jdx) in [#1419](https://github.com/jdx/usage/pull/1419)

### 🐛 Bug Fixes

- **(bash)** preserve colon-prefixed completion words by [@jdx](https://github.com/jdx) in [#1405](https://github.com/jdx/usage/pull/1405)

### 📚 Documentation

- write PR titles and descriptions for release notes by [@jdx](https://github.com/jdx) in [#1415](https://github.com/jdx/usage/pull/1415)

### ⚡ Performance

- **(cli)** shrink help sorting without allocating cached keys by [@jdx](https://github.com/jdx) in [#1396](https://github.com/jdx/usage/pull/1396)
- **(cli)** make advanced help and runtime spec serialization optional by [@jdx](https://github.com/jdx) in [#1399](https://github.com/jdx/usage/pull/1399)
- **(cli)** share help sorting and skip unused rendering work by [@jdx](https://github.com/jdx) in [#1400](https://github.com/jdx/usage/pull/1400)
- **(cli)** avoid color analysis for plain help by [@jdx](https://github.com/jdx) in [#1401](https://github.com/jdx/usage/pull/1401)

### 🔍 Other Changes

- **(ci)** use self-repository workflow references by [@jdx](https://github.com/jdx) in [#1409](https://github.com/jdx/usage/pull/1409)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1398](https://github.com/jdx/usage/pull/1398)
- update jdx/renovate-config digest to 8cabc2e by [@renovate[bot]](https://github.com/renovate[bot]) in [#1406](https://github.com/jdx/usage/pull/1406)
- update zizmorcore/zizmor-action action to v0.6.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1403](https://github.com/jdx/usage/pull/1403)
- update dependency go to v1.27.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1407](https://github.com/jdx/usage/pull/1407)
- update actions/deploy-pages action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1404](https://github.com/jdx/usage/pull/1404)
- update communique to v1.4.0 by [@jdx](https://github.com/jdx) in [#1416](https://github.com/jdx/usage/pull/1416)

### New Contributors

- @lu-zero made their first contribution in [#1414](https://github.com/jdx/usage/pull/1414)

## [6.8.0](https://github.com/jdx/usage/compare/v6.7.1..v6.8.0) - 2026-09-06

### 🚀 Features

- **(cli)** publish native completions in packslip by [@jdx](https://github.com/jdx) in [#1388](https://github.com/jdx/usage/pull/1388)
- **(docs)** configure markdown link extensions by [@jdx](https://github.com/jdx) in [#1394](https://github.com/jdx/usage/pull/1394)

### 🐛 Bug Fixes

- **(docs)** render optional subcommands and mount synopses by [@jdx](https://github.com/jdx) in [#1393](https://github.com/jdx/usage/pull/1393)
- **(docs)** preserve markdown code blocks and headings by [@jdx](https://github.com/jdx) in [#1392](https://github.com/jdx/usage/pull/1392)
- **(manpage)** render mount synopses and custom command names by [@jdx](https://github.com/jdx) in [#1395](https://github.com/jdx/usage/pull/1395)

### 📚 Documentation

- improve guides, navigation, and landing page by [@jdx](https://github.com/jdx) in [#1391](https://github.com/jdx/usage/pull/1391)

### 📦️ Dependency Updates

- bump mr-boxington to 1.8.3 by [@jdx](https://github.com/jdx) in [#1390](https://github.com/jdx/usage/pull/1390)

## [6.7.1](https://github.com/jdx/usage/compare/v6.7.0..v6.7.1) - 2026-09-05

### 🐛 Bug Fixes

- **(cli)** trigger release pr by [@jdx](https://github.com/jdx) in [31c9336](https://github.com/jdx/usage/commit/31c9336c37e08c9b93bf4e022b07731ad9e8e522)

### 🔍 Other Changes

- bypass mbx for universal macos release builds by [@jdx](https://github.com/jdx) in [#1385](https://github.com/jdx/usage/pull/1385)
- allow empty commits to trigger release prs by [@jdx](https://github.com/jdx) in [#1386](https://github.com/jdx/usage/pull/1386)

## [6.7.0](https://github.com/jdx/usage/compare/v6.6.1..v6.7.0) - 2026-09-05

### 🚀 Features

- **(help)** add semantic command styling by [@jdx](https://github.com/jdx) in [#1375](https://github.com/jdx/usage/pull/1375)

### 🐛 Bug Fixes

- **(cli)** show help for bare exec command by [@jdx](https://github.com/jdx) in [#1361](https://github.com/jdx/usage/pull/1361)
- **(docs)** make indented-blocks-to-code-fences reach single-file markdown by [@jdx](https://github.com/jdx) in [#1367](https://github.com/jdx/usage/pull/1367)
- **(parse)** report next implicit clause argument by [@3w36zj6](https://github.com/3w36zj6) in [#1372](https://github.com/jdx/usage/pull/1372)

### 📚 Documentation

- **(cli)** rewrite cli help text and guide pages by [@jdx](https://github.com/jdx) in [#1364](https://github.com/jdx/usage/pull/1364)

### New Contributors

- @3w36zj6 made their first contribution in [#1372](https://github.com/jdx/usage/pull/1372)

## [6.6.1](https://github.com/jdx/usage/compare/v6.6.0..v6.6.1) - 2026-09-01

### 🐛 Bug Fixes

- **(complete)** complete attached long flag values by [@nfvelten](https://github.com/nfvelten) in [#1349](https://github.com/jdx/usage/pull/1349)
- **(docs)** strip authored ANSI from plain help by [@jdx](https://github.com/jdx) in [#1357](https://github.com/jdx/usage/pull/1357)

### New Contributors

- @nfvelten made their first contribution in [#1349](https://github.com/jdx/usage/pull/1349)

## [6.6.0](https://github.com/jdx/usage/compare/v6.5.0..v6.6.0) - 2026-08-30

### 🚀 Features

- **(parse)** support scoped flags in implicit clauses by [@jdx](https://github.com/jdx) in [#1343](https://github.com/jdx/usage/pull/1343)

## [6.5.0](https://github.com/jdx/usage/compare/v6.4.1..v6.5.0) - 2026-08-28

### 🚀 Features

- **(argv,derive)** add compiled clause support by [@jdx](https://github.com/jdx) in [#1320](https://github.com/jdx/usage/pull/1320)
- **(complete)** complete sigil-prefixed positionals by [@jdx](https://github.com/jdx) in [#1319](https://github.com/jdx/usage/pull/1319)
- **(spec,parse)** add sigil-classified positional arguments by [@jdx](https://github.com/jdx) in [#1322](https://github.com/jdx/usage/pull/1322)
- **(spec,parse)** add repeatable clause groups by [@jdx](https://github.com/jdx) in [#1321](https://github.com/jdx/usage/pull/1321)

### 🐛 Bug Fixes

- **(zsh)** complete aliases with argument prefixes by [@halms](https://github.com/halms) in [#1330](https://github.com/jdx/usage/pull/1330)

### New Contributors

- @halms made their first contribution in [#1330](https://github.com/jdx/usage/pull/1330)

## [6.4.1](https://github.com/jdx/usage/compare/v6.4.0..v6.4.1) - 2026-08-26

### 🐛 Bug Fixes

- **(cli)** color interpreted help output by [@jdx](https://github.com/jdx) in [#1309](https://github.com/jdx/usage/pull/1309)
- **(docs)** omit hidden commands from markdown by [@jdx](https://github.com/jdx) in [#1315](https://github.com/jdx/usage/pull/1315)
- **(parse)** require opt-in for negative flag values by [@jdx](https://github.com/jdx) in [#1317](https://github.com/jdx/usage/pull/1317)
- **(parse)** align negative values across parse phases by [@jdx](https://github.com/jdx) in [#1318](https://github.com/jdx/usage/pull/1318)
- simplify required-unless predicates by [@jdx](https://github.com/jdx) in [#1326](https://github.com/jdx/usage/pull/1326)

### 🔍 Other Changes

- **(sponsors)** replace 37signals with omacom foundation by [@jdx](https://github.com/jdx) in [#1324](https://github.com/jdx/usage/pull/1324)
- lower published crate msrv to 1.91 by [@jdx](https://github.com/jdx) in [#1314](https://github.com/jdx/usage/pull/1314)

### 📦️ Dependency Updates

- update rust crate winnow to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1313](https://github.com/jdx/usage/pull/1313)

## [6.4.0](https://github.com/jdx/usage/compare/v6.3.0..v6.4.0) - 2026-08-24

### 🚀 Features

- **(config)** add XDG file layers by [@jdx](https://github.com/jdx) in [#1303](https://github.com/jdx/usage/pull/1303)

### 🐛 Bug Fixes

- **(cli)** improve terminal help layout by [@jdx](https://github.com/jdx) in [#1304](https://github.com/jdx/usage/pull/1304)
- **(zsh)** forward cursor to generated completions by [@jdx](https://github.com/jdx) in [#1300](https://github.com/jdx/usage/pull/1300)

### 🚜 Refactor

- **(lib)** reduce dependency footprint by [@jdx](https://github.com/jdx) in [#1301](https://github.com/jdx/usage/pull/1301)

## [6.3.0](https://github.com/jdx/usage/compare/v6.2.0..v6.3.0) - 2026-08-24

### 🚀 Features

- **(spec)** render heading prose in the Go help renderer by [@jdx](https://github.com/jdx) in [#1290](https://github.com/jdx/usage/pull/1290)

### 🐛 Bug Fixes

- **(cli)** keep long entries from widening help columns by [@jdx](https://github.com/jdx) in [#1293](https://github.com/jdx/usage/pull/1293)
- **(cli)** omit repeatability markers from output by [@jdx](https://github.com/jdx) in [#1295](https://github.com/jdx/usage/pull/1295)

## [6.2.0](https://github.com/jdx/usage/compare/v6.1.1..v6.2.0) - 2026-08-24

### 🚀 Features

- **(argv)** add embedded parse outcomes by [@jdx](https://github.com/jdx) in [#1250](https://github.com/jdx/usage/pull/1250)
- **(cli)** render inline formatting in help text by [@jdx](https://github.com/jdx) in [#1245](https://github.com/jdx/usage/pull/1245)
- **(cli)** split grouped help template sections by [@jdx](https://github.com/jdx) in [#1251](https://github.com/jdx/usage/pull/1251)
- **(complete)** add presentation labels to candidates by [@jdx](https://github.com/jdx) in [#1239](https://github.com/jdx/usage/pull/1239)
- **(complete)** expose structured completion traces by [@jdx](https://github.com/jdx) in [#1241](https://github.com/jdx/usage/pull/1241)
- **(complete)** add semantic candidate kinds by [@jdx](https://github.com/jdx) in [#1242](https://github.com/jdx/usage/pull/1242)
- **(complete)** add Elvish runtime completions by [@jdx](https://github.com/jdx) in [#1243](https://github.com/jdx/usage/pull/1243)
- **(derive)** let argument groups carry values by [@jdx](https://github.com/jdx) in [#1253](https://github.com/jdx/usage/pull/1253)
- **(derive)** add typed command finalization by [@jdx](https://github.com/jdx) in [#1254](https://github.com/jdx/usage/pull/1254)
- **(derive)** add runtime-computed defaults by [@jdx](https://github.com/jdx) in [#1256](https://github.com/jdx/usage/pull/1256)
- **(derive)** dispatch embedded control requests by [@jdx](https://github.com/jdx) in [#1270](https://github.com/jdx/usage/pull/1270)
- **(derive)** emit embedded_outcome_into for converted CLIs by [@jdx](https://github.com/jdx) in [#1281](https://github.com/jdx/usage/pull/1281)
- **(docs)** allow overriding markdown templates by [@jdx](https://github.com/jdx) in [#1267](https://github.com/jdx/usage/pull/1267)
- **(docs)** default to compact markdown references by [@jdx](https://github.com/jdx) in [#1272](https://github.com/jdx/usage/pull/1272)
- **(docs)** polish compact markdown references by [@jdx](https://github.com/jdx) in [#1280](https://github.com/jdx/usage/pull/1280)
- **(help)** expose addressable help topics by [@jdx](https://github.com/jdx) in [#1257](https://github.com/jdx/usage/pull/1257)
- **(help)** list commands by name in one aligned column by [@jdx](https://github.com/jdx) in [#1284](https://github.com/jdx/usage/pull/1284)
- **(help)** wrap the short help page by [@jdx](https://github.com/jdx) in [#1287](https://github.com/jdx/usage/pull/1287)
- **(parse)** add structured diagnostic reports by [@jdx](https://github.com/jdx) in [#1255](https://github.com/jdx/usage/pull/1255)
- **(parse)** add opt-in response files by [@jdx](https://github.com/jdx) in [#1259](https://github.com/jdx/usage/pull/1259)
- **(parse)** preserve ordered argument groups by [@jdx](https://github.com/jdx) in [#1271](https://github.com/jdx/usage/pull/1271)
- **(spec)** declare command outputs and exit codes by [@jdx](https://github.com/jdx) in [#1249](https://github.com/jdx/usage/pull/1249)
- **(spec)** add surface availability metadata by [@jdx](https://github.com/jdx) in [#1258](https://github.com/jdx/usage/pull/1258)
- **(spec)** add semantic note and warning blocks by [@jdx](https://github.com/jdx) in [#1273](https://github.com/jdx/usage/pull/1273)
- **(spec)** add output media types by [@jdx](https://github.com/jdx) in [#1274](https://github.com/jdx/usage/pull/1274)
- **(spec)** add help prose to heading sections by [@jdx](https://github.com/jdx) in [#1282](https://github.com/jdx/usage/pull/1282)
- add dynamic command catalogs by [@jdx](https://github.com/jdx) in [#1275](https://github.com/jdx/usage/pull/1275)

### 🐛 Bug Fixes

- **(completion)** handle attached values and emit built-ins by [@jdx](https://github.com/jdx) in [#1277](https://github.com/jdx/usage/pull/1277)
- **(derive)** preserve flattened command metadata by [@jdx](https://github.com/jdx) in [#1268](https://github.com/jdx/usage/pull/1268)
- **(derive)** skip choice checks for typed defaults by [@jdx](https://github.com/jdx) in [#1269](https://github.com/jdx/usage/pull/1269)
- **(derive)** suppress generated partial field lint by [@jdx](https://github.com/jdx) in [#1278](https://github.com/jdx/usage/pull/1278)
- **(derive)** keep an invalid choice after an override displaces the flag by [@jdx](https://github.com/jdx) in [#1286](https://github.com/jdx/usage/pull/1286)
- **(spec)** make the two KDL writers agree on three more nodes by [@jdx](https://github.com/jdx) in [#1289](https://github.com/jdx/usage/pull/1289)

### 🚜 Refactor

- **(deps)** replace versions with semver by [@jdx](https://github.com/jdx) in [#1285](https://github.com/jdx/usage/pull/1285)

### ⚡ Performance

- **(argv)** reduce sort code size by [@jdx](https://github.com/jdx) in [#1264](https://github.com/jdx/usage/pull/1264)
- **(markdown)** skip empty admonition context by [@jdx](https://github.com/jdx) in [#1279](https://github.com/jdx/usage/pull/1279)
- document usage-rs parser tradeoffs by [@jdx](https://github.com/jdx) in [#1265](https://github.com/jdx/usage/pull/1265)

### 🛡️ Security

- **(complete)** filter path candidates by extension by [@jdx](https://github.com/jdx) in [#1240](https://github.com/jdx/usage/pull/1240)

### 🔍 Other Changes

- update usage of deprecated `str downcase` thingy in nushell by [@TheBearodactyl](https://github.com/TheBearodactyl) in [#1262](https://github.com/jdx/usage/pull/1262)

### New Contributors

- @TheBearodactyl made their first contribution in [#1262](https://github.com/jdx/usage/pull/1262)

## [6.1.1](https://github.com/jdx/usage/compare/v6.1.0..v6.1.1) - 2026-08-23

### 🐛 Bug Fixes

- **(argv)** simplify generated completion headers by [@jdx](https://github.com/jdx) in [#1226](https://github.com/jdx/usage/pull/1226)
- **(argv)** plan for the target platform, not the host by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1233](https://github.com/jdx/usage/pull/1233)
- **(complete)** keep the path separator the caller typed by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1230](https://github.com/jdx/usage/pull/1230)
- **(config)** report config paths without the verbatim prefix by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1232](https://github.com/jdx/usage/pull/1232)
- **(docs)** separate visible flag aliases by [@jdx](https://github.com/jdx) in [#1228](https://github.com/jdx/usage/pull/1228)
- **(test)** compile the platform-conditional fixtures warning-free on windows by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1234](https://github.com/jdx/usage/pull/1234)

### ⚡ Performance

- **(derive)** outline invalid-value error construction from generated builds by [@jdx](https://github.com/jdx) in [#1235](https://github.com/jdx/usage/pull/1235)
- **(derive)** share the repeated-value collection loop across fields by [@jdx](https://github.com/jdx) in [#1236](https://github.com/jdx/usage/pull/1236)

### 🧪 Testing

- **(windows)** let the suite run where zsh, fish and bash-completion are not by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1229](https://github.com/jdx/usage/pull/1229)

## [6.1.0](https://github.com/jdx/usage/compare/v6.0.0..v6.1.0) - 2026-08-22

### 🚀 Features

- **(cli)** read settings under a prefix mise does not strip by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#1213](https://github.com/jdx/usage/pull/1213)
- **(derive)** dispatch more of the matches CLIs already write by [@jdx](https://github.com/jdx) in [#1221](https://github.com/jdx/usage/pull/1221)
- **(spec)** apply runtime identity and flatten headings in help by [@jdx](https://github.com/jdx) in [#1220](https://github.com/jdx/usage/pull/1220)

### 🐛 Bug Fixes

- **(derive)** flow long help and emit kdl raw multiline strings by [@jdx](https://github.com/jdx) in [#1215](https://github.com/jdx/usage/pull/1215)

### 📚 Documentation

- **(rust)** drop the restated one-declaration line from the intro by [@jdx](https://github.com/jdx) in [#1211](https://github.com/jdx/usage/pull/1211)
- **(spec)** complete KDL reference by [@jdx](https://github.com/jdx) in [#1214](https://github.com/jdx/usage/pull/1214)

## [6.0.0](https://github.com/jdx/usage/compare/v5.1.0..v6.0.0) - 2026-08-22

### 🚀 Features

- **(argv)** add a zero-allocation argv parser by [@jdx](https://github.com/jdx) in [#798](https://github.com/jdx/usage/pull/798)
- **(argv)** emit a usage spec from static metadata by [@jdx](https://github.com/jdx) in [#801](https://github.com/jdx/usage/pull/801)
- **(argv)** a bound stops a variadic by [@jdx](https://github.com/jdx) in [#826](https://github.com/jdx/usage/pull/826)
- **(argv)** route a word that names nothing to the default subcommand by [@jdx](https://github.com/jdx) in [#848](https://github.com/jdx/usage/pull/848)
- **(argv)** join static tables at compile time by [@jdx](https://github.com/jdx) in [#851](https://github.com/jdx/usage/pull/851)
- **(argv)** render the usage line, byte-identical to usage-lib's by [@jdx](https://github.com/jdx) in [#854](https://github.com/jdx/usage/pull/854)
- **(argv)** render `-h`, byte-identical to usage-lib's by [@jdx](https://github.com/jdx) in [#860](https://github.com/jdx/usage/pull/860)
- **(argv)** render `--help` too, byte-identical to usage-lib's by [@jdx](https://github.com/jdx) in [#866](https://github.com/jdx/usage/pull/866)
- **(argv)** answer `--help` and `-h` by [@jdx](https://github.com/jdx) in [#870](https://github.com/jdx/usage/pull/870)
- **(argv)** answer the `help` subcommand by [@jdx](https://github.com/jdx) in [#872](https://github.com/jdx/usage/pull/872)
- **(argv)** split a command line the way the shell that typed it would by [@jdx](https://github.com/jdx) in [#874](https://github.com/jdx/usage/pull/874)
- **(argv)** read the cursor's position off a real parse by [@jdx](https://github.com/jdx) in [#876](https://github.com/jdx/usage/pull/876)
- **(argv)** offer what the reference offers, from compiled tables by [@jdx](https://github.com/jdx) in [#877](https://github.com/jdx/usage/pull/877)
- **(argv)** generate the shell script each shell wants by [@jdx](https://github.com/jdx) in [#887](https://github.com/jdx/usage/pull/887)
- **(argv)** let a Rust function answer for a value by [@jdx](https://github.com/jdx) in [#888](https://github.com/jdx/usage/pull/888)
- **(argv)** write the `run=` a declared completer answers by [@jdx](https://github.com/jdx) in [#890](https://github.com/jdx/usage/pull/890)
- **(argv)** say what went wrong the way clap says it by [@jdx](https://github.com/jdx) in [#895](https://github.com/jdx/usage/pull/895)
- **(argv)** suggest what was probably meant by [@jdx](https://github.com/jdx) in [#897](https://github.com/jdx/usage/pull/897)
- **(argv)** answer `--version`, which an adopter loses on the way from clap by [@jdx](https://github.com/jdx) in [#909](https://github.com/jdx/usage/pull/909)
- **(argv)** a flag whose value may be left off by [@jdx](https://github.com/jdx) in [#969](https://github.com/jdx/usage/pull/969)
- **(argv)** take flag-like detached values when declared by [@jdx](https://github.com/jdx) in [#1012](https://github.com/jdx/usage/pull/1012)
- **(bench)** count what a parse allocates, and stop allocating for commands nobody ran by [@jdx](https://github.com/jdx) in [#829](https://github.com/jdx/usage/pull/829)
- **(cli)** hold a spec's declaration order, the way clap-sort holds a clap CLI's by [@jdx](https://github.com/jdx) in [#915](https://github.com/jdx/usage/pull/915)
- **(cli)** parse usage's own command line with the parser usage ships by [@jdx](https://github.com/jdx) in [#965](https://github.com/jdx/usage/pull/965)
- **(cli)** support long version text by [@jdx](https://github.com/jdx) in [#1120](https://github.com/jdx/usage/pull/1120)
- **(cli)** check that examples still parse, and let the derive declare them by [@jdx](https://github.com/jdx) in [#1168](https://github.com/jdx/usage/pull/1168)
- **(cli)** add usage explain by [@jdx](https://github.com/jdx) in [#1179](https://github.com/jdx/usage/pull/1179)
- **(cli)** add usage diff for spec compatibility checking by [@jdx](https://github.com/jdx) in [#1171](https://github.com/jdx/usage/pull/1171)
- **(complete)** complete config keys and values from the spec by [@jdx](https://github.com/jdx) in [#840](https://github.com/jdx/usage/pull/840)
- **(complete)** add async runtime overlays by [@jdx](https://github.com/jdx) in [#1060](https://github.com/jdx/usage/pull/1060)
- **(complete)** support command value hints by [@jdx](https://github.com/jdx) in [#1081](https://github.com/jdx/usage/pull/1081)
- **(complete)** add shell quoting filter by [@jdx](https://github.com/jdx) in [#1114](https://github.com/jdx/usage/pull/1114)
- **(complete)** support full value hint vocabulary by [@jdx](https://github.com/jdx) in [#1119](https://github.com/jdx/usage/pull/1119)
- **(complete)** expand partial path segments by [@jdx](https://github.com/jdx) in [#1128](https://github.com/jdx/usage/pull/1128)
- **(complete)** support shell alias registration by [@jdx](https://github.com/jdx) in [#1158](https://github.com/jdx/usage/pull/1158)
- **(complete)** **breaking** remove the vendored bash-completion copy by [@jdx](https://github.com/jdx) in [#1176](https://github.com/jdx/usage/pull/1176)
- **(complete)** install a completion script where its shell looks for it by [@jdx](https://github.com/jdx) in [#1188](https://github.com/jdx/usage/pull/1188)
- **(config)** read config files as a layer by [@jdx](https://github.com/jdx) in [#856](https://github.com/jdx/usage/pull/856)
- **(config)** explain why a setting has the value it has by [@jdx](https://github.com/jdx) in [#857](https://github.com/jdx/usage/pull/857)
- **(config)** read a resolution as the types a struct holds by [@jdx](https://github.com/jdx) in [#862](https://github.com/jdx/usage/pull/862)
- **(config)** generate the settings registry from the spec by [@jdx](https://github.com/jdx) in [#864](https://github.com/jdx/usage/pull/864)
- **(config)** generate the settings struct a CLI reads by [@jdx](https://github.com/jdx) in [#865](https://github.com/jdx/usage/pull/865)
- **(config)** hold a value to the choices its setting declares by [@jdx](https://github.com/jdx) in [#868](https://github.com/jdx/usage/pull/868)
- **(config)** carry a setting's choices into the generated registry by [@jdx](https://github.com/jdx) in [#869](https://github.com/jdx/usage/pull/869)
- **(config)** say what sort of thing each warning is by [@jdx](https://github.com/jdx) in [#873](https://github.com/jdx/usage/pull/873)
- **(config)** carry the flags a setting declares into its registry by [@jdx](https://github.com/jdx) in [#880](https://github.com/jdx/usage/pull/880)
- **(config)** read the command line as a layer by [@jdx](https://github.com/jdx) in [#881](https://github.com/jdx/usage/pull/881)
- **(config)** compare the flags a spec declares with the flags a CLI binds by [@jdx](https://github.com/jdx) in [#884](https://github.com/jdx/usage/pull/884)
- **(config)** support optional props and aliases by [@jdx](https://github.com/jdx) in [#1134](https://github.com/jdx/usage/pull/1134)
- **(config)** read YAML config files by [@jdx](https://github.com/jdx) in [#1192](https://github.com/jdx/usage/pull/1192)
- **(config)** ask for provenance by key, like a value by [@jdx](https://github.com/jdx) in [#1195](https://github.com/jdx/usage/pull/1195)
- **(config)** a read that keeps every setting that reads by [@jdx](https://github.com/jdx) in [#1196](https://github.com/jdx/usage/pull/1196)
- **(config)** close Config derive and spec authoring gaps by [@jdx](https://github.com/jdx) in [#1202](https://github.com/jdx/usage/pull/1202)
- **(config)** gate deprecated settings by explicit CLI version by [@jdx](https://github.com/jdx) in [#1201](https://github.com/jdx/usage/pull/1201)
- **(derive)** compile a struct into parse tables and a spec by [@jdx](https://github.com/jdx) in [#803](https://github.com/jdx/usage/pull/803)
- **(derive)** compile subcommands from an enum by [@jdx](https://github.com/jdx) in [#816](https://github.com/jdx/usage/pull/816)
- **(derive)** check what a parse cannot decide on its own by [@jdx](https://github.com/jdx) in [#817](https://github.com/jdx/usage/pull/817)
- **(derive)** nest commands to any depth by [@jdx](https://github.com/jdx) in [#818](https://github.com/jdx/usage/pull/818)
- **(derive)** declare which flags conflict and which require each other by [@jdx](https://github.com/jdx) in [#820](https://github.com/jdx/usage/pull/820)
- **(derive)** let a flag displace another, the last one given winning by [@jdx](https://github.com/jdx) in [#821](https://github.com/jdx/usage/pull/821)
- **(derive)** let a command answer to more than one name by [@jdx](https://github.com/jdx) in [#827](https://github.com/jdx/usage/pull/827)
- **(derive)** let a variant hold its command in a `Box` by [@jdx](https://github.com/jdx) in [#828](https://github.com/jdx/usage/pull/828)
- **(derive)** let a field be the type it means by [@jdx](https://github.com/jdx) in [#833](https://github.com/jdx/usage/pull/833)
- **(derive)** declare the words a value may be by [@jdx](https://github.com/jdx) in [#838](https://github.com/jdx/usage/pull/838)
- **(derive)** hold the bytes a word arrived as by [@jdx](https://github.com/jdx) in [#841](https://github.com/jdx/usage/pull/841)
- **(derive)** declare the properties mise patches in by hand by [@jdx](https://github.com/jdx) in [#842](https://github.com/jdx/usage/pull/842)
- **(derive)** accept a value the OS accepts and UTF-8 does not by [@jdx](https://github.com/jdx) in [#844](https://github.com/jdx/usage/pull/844)
- **(derive)** share declarations between commands with flatten by [@jdx](https://github.com/jdx) in [#852](https://github.com/jdx/usage/pull/852)
- **(derive)** say three things about a CLI the spec could and the derive could not by [@jdx](https://github.com/jdx) in [#853](https://github.com/jdx/usage/pull/853)
- **(derive)** answer a completion request from the binary itself by [@jdx](https://github.com/jdx) in [#885](https://github.com/jdx/usage/pull/885)
- **(derive)** bind a flag to a setting, from what the parser saw by [@jdx](https://github.com/jdx) in [#889](https://github.com/jdx/usage/pull/889)
- **(derive)** a setting can be declared wherever a flag is by [@jdx](https://github.com/jdx) in [#896](https://github.com/jdx/usage/pull/896)
- **(derive)** let a field name the function that completes it by [@jdx](https://github.com/jdx) in [#892](https://github.com/jdx/usage/pull/892)
- **(derive)** say how an argument relates to `--`, all four ways by [@jdx](https://github.com/jdx) in [#900](https://github.com/jdx/usage/pull/900)
- **(derive)** a default a collecting field can hold by [@jdx](https://github.com/jdx) in [#902](https://github.com/jdx/usage/pull/902)
- **(derive)** say what a command does to the world by [@jdx](https://github.com/jdx) in [#905](https://github.com/jdx/usage/pull/905)
- **(derive)** name a value the way clap names it, and say which usage can read the spec by [@jdx](https://github.com/jdx) in [#907](https://github.com/jdx/usage/pull/907)
- **(derive)** let `parse()` answer a failure the way a program does by [@jdx](https://github.com/jdx) in [#910](https://github.com/jdx/usage/pull/910)
- **(derive)** read the package's version, and be called what the binary is called by [@jdx](https://github.com/jdx) in [#917](https://github.com/jdx/usage/pull/917)
- **(derive)** a command that takes nothing can be written that way by [@jdx](https://github.com/jdx) in [#923](https://github.com/jdx/usage/pull/923)
- **(derive)** say that a command cannot be run alone, which it knew and did not write by [@jdx](https://github.com/jdx) in [#937](https://github.com/jdx/usage/pull/937)
- **(derive)** keep command aliases on their args by [@jdx](https://github.com/jdx) in [#946](https://github.com/jdx/usage/pull/946)
- **(derive)** preserve verbatim doc comments by [@jdx](https://github.com/jdx) in [#949](https://github.com/jdx/usage/pull/949)
- **(derive)** support path value hints by [@jdx](https://github.com/jdx) in [#951](https://github.com/jdx/usage/pull/951)
- **(derive)** declare a group where the flags are declared by [@jdx](https://github.com/jdx) in [#934](https://github.com/jdx/usage/pull/934)
- **(derive)** add value-conditional requirements by [@jdx](https://github.com/jdx) in [#1002](https://github.com/jdx/usage/pull/1002)
- **(derive)** add skip for fields that are not arguments by [@jdx](https://github.com/jdx) in [#1009](https://github.com/jdx/usage/pull/1009)
- **(derive)** support inline subcommand fields by [@jdx](https://github.com/jdx) in [#1055](https://github.com/jdx/usage/pull/1055)
- **(derive)** accept runtime metadata expressions by [@jdx](https://github.com/jdx) in [#1056](https://github.com/jdx/usage/pull/1056)
- **(derive)** accept clap value attributes by [@jdx](https://github.com/jdx) in [#1057](https://github.com/jdx/usage/pull/1057)
- **(derive)** parse full argv with program name by [@jdx](https://github.com/jdx) in [#1063](https://github.com/jdx/usage/pull/1063)
- **(derive)** support clap no binary name by [@jdx](https://github.com/jdx) in [#1064](https://github.com/jdx/usage/pull/1064)
- **(derive)** support unit command structs by [@jdx](https://github.com/jdx) in [#1071](https://github.com/jdx/usage/pull/1071)
- **(derive)** reuse args across commands by [@jdx](https://github.com/jdx) in [#1076](https://github.com/jdx/usage/pull/1076)
- **(derive)** support runtime program identity by [@jdx](https://github.com/jdx) in [#1078](https://github.com/jdx/usage/pull/1078)
- **(derive)** preserve value enum metadata by [@jdx](https://github.com/jdx) in [#1079](https://github.com/jdx/usage/pull/1079)
- **(derive)** accept clap field spellings by [@jdx](https://github.com/jdx) in [#1086](https://github.com/jdx/usage/pull/1086)
- **(derive)** preserve hidden flag aliases by [@jdx](https://github.com/jdx) in [#1087](https://github.com/jdx/usage/pull/1087)
- **(derive)** resolve relationships through flatten by [@jdx](https://github.com/jdx) in [#1088](https://github.com/jdx/usage/pull/1088)
- **(derive)** support flattened overrides by [@jdx](https://github.com/jdx) in [#1089](https://github.com/jdx/usage/pull/1089)
- **(derive)** preserve flattened help headings by [@jdx](https://github.com/jdx) in [#1090](https://github.com/jdx/usage/pull/1090)
- **(derive)** support clap casing policies by [@jdx](https://github.com/jdx) in [#1094](https://github.com/jdx/usage/pull/1094)
- **(derive)** bind value enums directly by [@jdx](https://github.com/jdx) in [#1110](https://github.com/jdx/usage/pull/1110)
- **(derive)** accept portable clap field spellings by [@jdx](https://github.com/jdx) in [#1135](https://github.com/jdx/usage/pull/1135)
- **(derive)** inherit clap command metadata by [@jdx](https://github.com/jdx) in [#1136](https://github.com/jdx/usage/pull/1136)
- **(derive)** support clap implicit groups by [@jdx](https://github.com/jdx) in [#1137](https://github.com/jdx/usage/pull/1137)
- **(derive)** generate command dispatch by [@jdx](https://github.com/jdx) in [#1182](https://github.com/jdx/usage/pull/1182)
- **(derive)** add usage::Config derive for settings declared in code by [@jdx](https://github.com/jdx) in [#1180](https://github.com/jdx/usage/pull/1180)
- **(derive)** close remaining PLAN gaps for 6.x by [@jdx](https://github.com/jdx) in [#1197](https://github.com/jdx/usage/pull/1197)
- **(docs)** support granular help visibility by [@jdx](https://github.com/jdx) in [#1107](https://github.com/jdx/usage/pull/1107)
- **(docs)** customize subcommand presentation by [@jdx](https://github.com/jdx) in [#1108](https://github.com/jdx/usage/pull/1108)
- **(docs)** color process-facing help by [@jdx](https://github.com/jdx) in [#1111](https://github.com/jdx/usage/pull/1111)
- **(docs)** support help width controls by [@jdx](https://github.com/jdx) in [#1113](https://github.com/jdx/usage/pull/1113)
- **(docs)** support next-line help layout by [@jdx](https://github.com/jdx) in [#1117](https://github.com/jdx/usage/pull/1117)
- **(docs)** support flattened subcommand help by [@jdx](https://github.com/jdx) in [#1118](https://github.com/jdx/usage/pull/1118)
- **(docs)** support explicit display order by [@jdx](https://github.com/jdx) in [#1121](https://github.com/jdx/usage/pull/1121)
- **(docs)** group subcommands under help headings by [@jdx](https://github.com/jdx) in [#1153](https://github.com/jdx/usage/pull/1153)
- **(docs)** add recursive help by [@jdx](https://github.com/jdx) in [#1132](https://github.com/jdx/usage/pull/1132)
- **(generate)** add json-schema for a CLI's config file by [@jdx](https://github.com/jdx) in [#839](https://github.com/jdx/usage/pull/839)
- **(go)** emit Go parse tables from a spec, which is what Go has instead of a derive by [@jdx](https://github.com/jdx) in [#931](https://github.com/jdx/usage/pull/931)
- **(go)** emit the cold table too, so generated code can apply the rules by [@jdx](https://github.com/jdx) in [#959](https://github.com/jdx/usage/pull/959)
- **(go)** render the usage line, from a third table that costs nothing unused by [@jdx](https://github.com/jdx) in [#964](https://github.com/jdx/usage/pull/964)
- **(go)** render a failure as something a person can act on by [@jdx](https://github.com/jdx) in [#977](https://github.com/jdx/usage/pull/977)
- **(go)** generate a struct per command, and the Parse that fills them by [@jdx](https://github.com/jdx) in [#990](https://github.com/jdx/usage/pull/990)
- **(go)** answer the completion request a shell sends by [@jdx](https://github.com/jdx) in [#1005](https://github.com/jdx/usage/pull/1005)
- **(go)** enforce value-conditional requirements by [@jdx](https://github.com/jdx) in [#1003](https://github.com/jdx/usage/pull/1003)
- **(help)** line the flag column up, and give the short page a column at all by [@jdx](https://github.com/jdx) in [#912](https://github.com/jdx/usage/pull/912)
- **(help)** list the flags a command inherits by [@jdx](https://github.com/jdx) in [#913](https://github.com/jdx/usage/pull/913)
- **(help)** list `--help` and `--version`, which every page answers by [@jdx](https://github.com/jdx) in [#914](https://github.com/jdx/usage/pull/914)
- **(lib)** add usage-rs facade by [@jdx](https://github.com/jdx) in [#963](https://github.com/jdx/usage/pull/963)
- **(lib)** ship usage-rs as the one-crate rust default by [@jdx](https://github.com/jdx) in [#1041](https://github.com/jdx/usage/pull/1041)
- **(parse)** support inferred prefixes by [@jdx](https://github.com/jdx) in [#1080](https://github.com/jdx/usage/pull/1080)
- **(parse)** support arg required else help by [@jdx](https://github.com/jdx) in [#1093](https://github.com/jdx/usage/pull/1093)
- **(parse)** add narrow token boundary controls by [@jdx](https://github.com/jdx) in [#1097](https://github.com/jdx/usage/pull/1097)
- **(parse)** preserve trailing delimiters by [@jdx](https://github.com/jdx) in [#1098](https://github.com/jdx/usage/pull/1098)
- **(parse)** add scalar repeat policy by [@jdx](https://github.com/jdx) in [#1102](https://github.com/jdx/usage/pull/1102)
- **(parse)** add subcommand requirement policy by [@jdx](https://github.com/jdx) in [#1103](https://github.com/jdx/usage/pull/1103)
- **(parse)** add argument subcommand conflicts by [@jdx](https://github.com/jdx) in [#1104](https://github.com/jdx/usage/pull/1104)
- **(parse)** add subcommand value precedence by [@jdx](https://github.com/jdx) in [#1105](https://github.com/jdx/usage/pull/1105)
- **(parse)** support missing optional positionals by [@jdx](https://github.com/jdx) in [#1106](https://github.com/jdx/usage/pull/1106)
- **(parse)** support optional flag values by [@jdx](https://github.com/jdx) in [#1109](https://github.com/jdx/usage/pull/1109)
- **(parse)** support custom help and version actions by [@jdx](https://github.com/jdx) in [#1123](https://github.com/jdx/usage/pull/1123)
- **(parse)** accept explicit boolean values by [@jdx](https://github.com/jdx) in [#1124](https://github.com/jdx/usage/pull/1124)
- **(parse)** support non-strict choices by [@jdx](https://github.com/jdx) in [#1127](https://github.com/jdx/usage/pull/1127)
- **(parse)** support ordered environment fallbacks by [@jdx](https://github.com/jdx) in [#1130](https://github.com/jdx/usage/pull/1130)
- **(parse)** warn at runtime when a deprecated declaration is used by [@jdx](https://github.com/jdx) in [#1186](https://github.com/jdx/usage/pull/1186)
- **(spec)** support flag relationships by [@jdx](https://github.com/jdx) in [#793](https://github.com/jdx/usage/pull/793)
- **(spec)** add help_heading, and render it by [@jdx](https://github.com/jdx) in [#802](https://github.com/jdx/usage/pull/802)
- **(spec)** allow a mount at the top level by [@jdx](https://github.com/jdx) in [#806](https://github.com/jdx/usage/pull/806)
- **(spec)** make unknown flags configurable, and keep them as values by [@jdx](https://github.com/jdx) in [#810](https://github.com/jdx/usage/pull/810)
- **(spec)** add `conflicts` to flags by [@jdx](https://github.com/jdx) in [#819](https://github.com/jdx/usage/pull/819)
- **(spec)** say that one flag needs another, which nothing here could by [@jdx](https://github.com/jdx) in [#925](https://github.com/jdx/usage/pull/925)
- **(spec)** **breaking** a group, for the rule that no single flag can state by [@jdx](https://github.com/jdx) in [#927](https://github.com/jdx/usage/pull/927)
- **(spec)** a flag that has to be given on its own by [@jdx](https://github.com/jdx) in [#941](https://github.com/jdx/usage/pull/941)
- **(spec)** split a value the way clap splits one by [@jdx](https://github.com/jdx) in [#961](https://github.com/jdx/usage/pull/961)
- **(spec)** add value-conditional requirements by [@jdx](https://github.com/jdx) in [#1001](https://github.com/jdx/usage/pull/1001)
- **(spec)** refuse a detached value when require_equals is set by [@jdx](https://github.com/jdx) in [#1013](https://github.com/jdx/usage/pull/1013)
- **(spec)** bind a value when a flag is given with none by [@jdx](https://github.com/jdx) in [#1015](https://github.com/jdx/usage/pull/1015)
- **(spec)** forward unmatched words as an external subcommand by [@jdx](https://github.com/jdx) in [#1021](https://github.com/jdx/usage/pull/1021)
- **(spec)** bind a default when another flag is given by [@jdx](https://github.com/jdx) in [#1023](https://github.com/jdx/usage/pull/1023)
- **(spec)** add portable expression validation by [@jdx](https://github.com/jdx) in [#1037](https://github.com/jdx/usage/pull/1037)
- **(spec)** add borrowed metadata overlays by [@jdx](https://github.com/jdx) in [#1059](https://github.com/jdx/usage/pull/1059)
- **(spec)** omit versions from metadata views by [@jdx](https://github.com/jdx) in [#1066](https://github.com/jdx/usage/pull/1066)
- **(spec)** support positional conflicts and groups by [@jdx](https://github.com/jdx) in [#1085](https://github.com/jdx/usage/pull/1085)
- **(spec)** add fixed arity value names by [@jdx](https://github.com/jdx) in [#1099](https://github.com/jdx/usage/pull/1099)
- **(spec)** complete relationship families by [@jdx](https://github.com/jdx) in [#1100](https://github.com/jdx/usage/pull/1100)
- **(spec)** expose package metadata by [@jdx](https://github.com/jdx) in [#1116](https://github.com/jdx/usage/pull/1116)
- **(spec)** add deprecation milestones by [@jdx](https://github.com/jdx) in [#1129](https://github.com/jdx/usage/pull/1129)
- **(spec)** add executable views by [@jdx](https://github.com/jdx) in [#1143](https://github.com/jdx/usage/pull/1143)
- **(spec)** add deprecated config environment aliases by [@jdx](https://github.com/jdx) in [#1159](https://github.com/jdx/usage/pull/1159)
- **(spec)** declare source_code_link_template on the derive by [@jdx](https://github.com/jdx) in [#1184](https://github.com/jdx/usage/pull/1184)
- **(spec)** answer __usage_spec__ from a binary's own tables by [@jdx](https://github.com/jdx) in [#1183](https://github.com/jdx/usage/pull/1183)
- **(spec)** reusable flag declarations with flagset and use by [@jdx](https://github.com/jdx) in [#1170](https://github.com/jdx/usage/pull/1170)
- **(spec)** **breaking** lower the derive's flatten into a flagset by [@jdx](https://github.com/jdx) in [#1172](https://github.com/jdx/usage/pull/1172)
- **(test)** a test harness for an adopter's own suite by [@jdx](https://github.com/jdx) in [#1181](https://github.com/jdx/usage/pull/1181)

### 🐛 Bug Fixes

- **(argv)** stop a repeatable flag from eating a positional by [@jdx](https://github.com/jdx) in [#799](https://github.com/jdx/usage/pull/799)
- **(argv)** inherit `unknown_flags`, which reached one command out of a tree by [@jdx](https://github.com/jdx) in [#939](https://github.com/jdx/usage/pull/939)
- **(argv)** reject duplicate flags by [@jdx](https://github.com/jdx) in [#945](https://github.com/jdx/usage/pull/945)
- **(argv)** show choices when a subcommand is required by [@jdx](https://github.com/jdx) in [#947](https://github.com/jdx/usage/pull/947)
- **(argv)** a bare `-` binds where it was typed by [@jdx](https://github.com/jdx) in [#986](https://github.com/jdx/usage/pull/986)
- **(argv)** put zsh's magic comment first, and print fish's candidates as data by [@jdx](https://github.com/jdx) in [#1033](https://github.com/jdx/usage/pull/1033)
- **(ci)** unblock releases by cutting usage-derive's dev-dependency by [@jdx](https://github.com/jdx) in [#811](https://github.com/jdx/usage/pull/811)
- **(ci)** check the version the crates promise, and promise one that is true by [@jdx](https://github.com/jdx) in [#918](https://github.com/jdx/usage/pull/918)
- **(clap)** say what clap would do with an unknown flag by [@jdx](https://github.com/jdx) in [#899](https://github.com/jdx/usage/pull/899)
- **(cli)** recognize about as root command help by [@jdx](https://github.com/jdx) in [#794](https://github.com/jdx/usage/pull/794)
- **(complete)** resolve config keys through aliases and renames by [@jdx](https://github.com/jdx) in [#1169](https://github.com/jdx/usage/pull/1169)
- **(config)** accept case-insensitive boolean words by [@jdx](https://github.com/jdx) in [#1207](https://github.com/jdx/usage/pull/1207)
- **(derive)** let a `--`-only argument follow a variadic by [@jdx](https://github.com/jdx) in [#823](https://github.com/jdx/usage/pull/823)
- **(derive)** three more descriptions a spec keeps and the derive lost by [@jdx](https://github.com/jdx) in [#861](https://github.com/jdx/usage/pull/861)
- **(derive)** name the mistake when `settings` has nothing to collect by [@jdx](https://github.com/jdx) in [#904](https://github.com/jdx/usage/pull/904)
- **(derive)** emit the tables beside the user's types, not in a module above them by [@jdx](https://github.com/jdx) in [#938](https://github.com/jdx/usage/pull/938)
- **(derive)** a global flag may be given once per command, not once per line by [@jdx](https://github.com/jdx) in [#991](https://github.com/jdx/usage/pull/991)
- **(derive)** separate value metadata from parsing by [@jdx](https://github.com/jdx) in [#1054](https://github.com/jdx/usage/pull/1054)
- **(derive)** make defaulted fields optional in metadata by [@jdx](https://github.com/jdx) in [#1065](https://github.com/jdx/usage/pull/1065)
- **(derive)** isolate process exit from adopters by [@jdx](https://github.com/jdx) in [#1139](https://github.com/jdx/usage/pull/1139)
- **(derive)** propagate redeclared global values by [@jdx](https://github.com/jdx) in [#1140](https://github.com/jdx/usage/pull/1140)
- **(derive)** preserve set-false actions by [@jdx](https://github.com/jdx) in [#1156](https://github.com/jdx/usage/pull/1156)
- **(derive)** name the count type in standing presence checks by [@jdx](https://github.com/jdx) in [#1205](https://github.com/jdx/usage/pull/1205)
- **(docs)** link multi-word commands to their real source files by [@jdx](https://github.com/jdx) in [#845](https://github.com/jdx/usage/pull/845)
- **(docs)** link every command to the file that implements it by [@jdx](https://github.com/jdx) in [#846](https://github.com/jdx/usage/pull/846)
- **(docs)** keep hidden entries out of help by [@jdx](https://github.com/jdx) in [#859](https://github.com/jdx/usage/pull/859)
- **(docs)** list visible flag aliases by [@jdx](https://github.com/jdx) in [#1112](https://github.com/jdx/usage/pull/1112)
- **(help)** a command's page should say what that command does by [@jdx](https://github.com/jdx) in [#911](https://github.com/jdx/usage/pull/911)
- **(help)** a declared name is not a short form, and blank help is no help by [@jdx](https://github.com/jdx) in [#916](https://github.com/jdx/usage/pull/916)
- **(help)** render the page for the mount the words reached by [@jdx](https://github.com/jdx) in [#928](https://github.com/jdx/usage/pull/928)
- **(help)** a description ending in a break adds no blank line by [@jdx](https://github.com/jdx) in [#970](https://github.com/jdx/usage/pull/970)
- **(lib)** validate every variadic fallback by [@jdx](https://github.com/jdx) in [#1049](https://github.com/jdx/usage/pull/1049)
- **(parse)** keep every `--` after the first by [@jdx](https://github.com/jdx) in [#809](https://github.com/jdx/usage/pull/809)
- **(parse)** stop losing a flag that is missing its value by [@jdx](https://github.com/jdx) in [#807](https://github.com/jdx/usage/pull/807)
- **(parse)** answer the five vectors the reference implementation was failing by [@jdx](https://github.com/jdx) in [#930](https://github.com/jdx/usage/pull/930)
- **(parse)** **breaking** a command that needs a subcommand says so by [@jdx](https://github.com/jdx) in [#992](https://github.com/jdx/usage/pull/992)
- **(parse)** keep optional validation lint-clean by [@jdx](https://github.com/jdx) in [#1141](https://github.com/jdx/usage/pull/1141)
- **(parse)** honor separator after automatic args by [@jdx](https://github.com/jdx) in [#1164](https://github.com/jdx/usage/pull/1164)
- **(parse)** let a bundle contain a supplied short by [@jdx](https://github.com/jdx) in [#1175](https://github.com/jdx/usage/pull/1175)
- **(spec)** make the config block survive being written out by [@jdx](https://github.com/jdx) in [#832](https://github.com/jdx/usage/pull/832)
- **(spec)** apply default_subcommand only at the root by [@jdx](https://github.com/jdx) in [#850](https://github.com/jdx/usage/pull/850)
- **(spec)** split a clap default by the delimiter clap splits it by by [@jdx](https://github.com/jdx) in [#901](https://github.com/jdx/usage/pull/901)
- **(spec)** rank a subcommand name above another command's alias by [@jdx](https://github.com/jdx) in [#967](https://github.com/jdx/usage/pull/967)
- **(spec)** preserve clap value count bounds by [@jdx](https://github.com/jdx) in [#1032](https://github.com/jdx/usage/pull/1032)
- **(spec)** deduplicate derived completers by [@jdx](https://github.com/jdx) in [#1072](https://github.com/jdx/usage/pull/1072)
- **(spec)** canonicalize derived kdl by [@jdx](https://github.com/jdx) in [#1095](https://github.com/jdx/usage/pull/1095)

### 🚜 Refactor

- **(deps)** **breaking** stop shipping features and crates nobody uses by [@jdx](https://github.com/jdx) in [#1185](https://github.com/jdx/usage/pull/1185)
- **(deps)** drop heck from usage-derive by [@jdx](https://github.com/jdx) in [#1187](https://github.com/jdx/usage/pull/1187)
- **(deps)** take expr-lang without the builtins a spec cannot reach by [@jdx](https://github.com/jdx) in [#1191](https://github.com/jdx/usage/pull/1191)

### 📚 Documentation

- **(plan)** tick landed clap gaps and stop quoting vector counts by [@jdx](https://github.com/jdx) in [#1027](https://github.com/jdx/usage/pull/1027)
- correct current Rust limitations by [@jdx](https://github.com/jdx) in [#1029](https://github.com/jdx/usage/pull/1029)
- audit 6.x release documentation by [@jdx](https://github.com/jdx) in [#1084](https://github.com/jdx/usage/pull/1084)
- add third-party license notices by [@jdx](https://github.com/jdx) in [#1174](https://github.com/jdx/usage/pull/1174)

### ⚡ Performance

- **(derive)** fill the partial through &mut instead of returning it by [@jdx](https://github.com/jdx) in [#980](https://github.com/jdx/usage/pull/980)
- **(derive)** hold one subcommand's partial, not every subcommand's by [@jdx](https://github.com/jdx) in [#981](https://github.com/jdx/usage/pull/981)
- **(derive)** drop proc-macro-crate transitive deps by [@jdx](https://github.com/jdx) in [#1042](https://github.com/jdx/usage/pull/1042)

### 🧪 Testing

- **(clap)** preserve choices in external adopter probes by [@jdx](https://github.com/jdx) in [#1157](https://github.com/jdx/usage/pull/1157)
- **(corpus)** pin what completes where the cursor is by [@jdx](https://github.com/jdx) in [#998](https://github.com/jdx/usage/pull/998)
- **(derive)** cover verbatim doc compatibility by [@jdx](https://github.com/jdx) in [#1092](https://github.com/jdx/usage/pull/1092)
- **(docs)** preserve fleet footer spacing by [@jdx](https://github.com/jdx) in [#1142](https://github.com/jdx/usage/pull/1142)
- **(fleet)** refresh typed adopter fixtures by [@jdx](https://github.com/jdx) in [#1115](https://github.com/jdx/usage/pull/1115)
- **(parse)** cover mounted command discovery by [@jdx](https://github.com/jdx) in [#1131](https://github.com/jdx/usage/pull/1131)
- **(parse)** add clap micro-conformance by [@jdx](https://github.com/jdx) in [#1133](https://github.com/jdx/usage/pull/1133)
- **(spec)** import the argv questions clap's suite answers and ours did not by [@jdx](https://github.com/jdx) in [#926](https://github.com/jdx/usage/pull/926)
- **(spec)** verify portable parser settings by [@jdx](https://github.com/jdx) in [#1053](https://github.com/jdx/usage/pull/1053)

### 🛡️ Security

- **(config)** resolve settings from layers, with provenance by [@jdx](https://github.com/jdx) in [#849](https://github.com/jdx/usage/pull/849)
- **(config)** read the environment as a layer by [@jdx](https://github.com/jdx) in [#867](https://github.com/jdx/usage/pull/867)
- **(config)** give a deprecation notice from anywhere along a rename chain by [@jdx](https://github.com/jdx) in [#893](https://github.com/jdx/usage/pull/893)
- **(derive)** keep parsed fields live for lints by [@jdx](https://github.com/jdx) in [#1138](https://github.com/jdx/usage/pull/1138)
- **(docs)** render the config block by [@jdx](https://github.com/jdx) in [#837](https://github.com/jdx/usage/pull/837)
- **(go)** render the page `-h` prints, matching usage-lib on all 211 of mise's by [@jdx](https://github.com/jdx) in [#974](https://github.com/jdx/usage/pull/974)
- **(go)** render `--help` too, matching usage-lib on all 211 of mise's long pages by [@jdx](https://github.com/jdx) in [#975](https://github.com/jdx/usage/pull/975)
- **(parse)** require exact command and flag names by [@jdx](https://github.com/jdx) in [#1096](https://github.com/jdx/usage/pull/1096)
- **(spec)** the config vocabulary by [@jdx](https://github.com/jdx) in [#835](https://github.com/jdx/usage/pull/835)

### 🔍 Other Changes

- **(docs)** remove stale mise spec fixture by [@jdx](https://github.com/jdx) in [#1200](https://github.com/jdx/usage/pull/1200)
- **(perf)** say when the clap ratio slides, and record why the derive is stricter by [@jdx](https://github.com/jdx) in [#996](https://github.com/jdx/usage/pull/996)
- agent/complete files by [@jdx](https://github.com/jdx) in [#883](https://github.com/jdx/usage/pull/883)

### 📦️ Dependency Updates

- update rust crate syn to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#808](https://github.com/jdx/usage/pull/808)
- update rust crate toml to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1016](https://github.com/jdx/usage/pull/1016)

## [5.1.0](https://github.com/jdx/usage/compare/v5.0.0..v5.1.0) - 2026-08-09

### 🚀 Features

- **(spec)** parse usage comments from strings by [@jdx](https://github.com/jdx) in [#782](https://github.com/jdx/usage/pull/782)

### 🐛 Bug Fixes

- **(spec)** avoid inferred metadata from included specs by [@jdx](https://github.com/jdx) in [#786](https://github.com/jdx/usage/pull/786)

### 🧪 Testing

- **(windows)** make the suite runnable on Windows by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#771](https://github.com/jdx/usage/pull/771)

### 📦️ Dependency Updates

- update rust crate rmcp to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#780](https://github.com/jdx/usage/pull/780)

## [5.0.0](https://github.com/jdx/usage/compare/v4.1.0..v5.0.0) - 2026-08-02

### 🚀 Features

- **(cli)** allow overriding the shell program with USAGE_SHELL_<SHELL> by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#767](https://github.com/jdx/usage/pull/767)

### 🐛 Bug Fixes

- **(cli)** forward parsed args to WSL bash via WSLENV on windows by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#764](https://github.com/jdx/usage/pull/764)
- **(cli)** let generate markdown write to stdout by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#766](https://github.com/jdx/usage/pull/766)
- **(complete)** use `type -P` so the CLI-presence guard ignores shell functions by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#760](https://github.com/jdx/usage/pull/760)
- **(parse)** enforce double_dash="required" for positional args by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#762](https://github.com/jdx/usage/pull/762)
- **(windows)** run `run=` scripts with sh when available by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#765](https://github.com/jdx/usage/pull/765)

### 🎨 Styling

- fix clippy and deprecation warnings in test and bench targets by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#763](https://github.com/jdx/usage/pull/763)

## [4.1.0](https://github.com/jdx/usage/compare/v4.0.0..v4.1.0) - 2026-07-30

### 🚀 Features

- **(cli)** declare what each usage command does to the world by [@jdx](https://github.com/jdx) in [#751](https://github.com/jdx/usage/pull/751)
- **(mcp)** serve a usage spec to an agent over stdio by [@jdx](https://github.com/jdx) in [#746](https://github.com/jdx/usage/pull/746)
- **(spec)** add a top-level `repository` field by [@jdx](https://github.com/jdx) in [#747](https://github.com/jdx/usage/pull/747)

### 🐛 Bug Fixes

- **(parse)** keep a re-declared global's aliases on one flag by [@jdx](https://github.com/jdx) in [#752](https://github.com/jdx/usage/pull/752)
- complete repeated variadic args by [@Jai-JAP](https://github.com/Jai-JAP) in [#753](https://github.com/jdx/usage/pull/753)

### New Contributors

- @Jai-JAP made their first contribution in [#753](https://github.com/jdx/usage/pull/753)

## [4.0.0](https://github.com/jdx/usage/compare/v3.6.0..v4.0.0) - 2026-07-25

### 🚀 Features

- **(spec)** allow effect= on flags and args by [@jdx](https://github.com/jdx) in [#742](https://github.com/jdx/usage/pull/742)

## [3.6.0](https://github.com/jdx/usage/compare/v3.5.7..v3.6.0) - 2026-07-25

### 🚀 Features

- **(spec)** add effect= to declare what a command does to the world by [@jdx](https://github.com/jdx) in [#739](https://github.com/jdx/usage/pull/739)

### 🚜 Refactor

- **(spec)** make missed SpecCommand fields a compile error, and fix the four that were already missed by [@jdx](https://github.com/jdx) in [#740](https://github.com/jdx/usage/pull/740)

## [3.5.7](https://github.com/jdx/usage/compare/v3.5.6..v3.5.7) - 2026-07-25

### 🐛 Bug Fixes

- **(parse)** don't leak the mounting CLI's flags into mounted commands; scan past non-global flags by [@jdx](https://github.com/jdx) in [#738](https://github.com/jdx/usage/pull/738)

## [3.5.6](https://github.com/jdx/usage/compare/v3.5.5..v3.5.6) - 2026-07-21

### 🐛 Bug Fixes

- **(cli)** avoid trailing semicolon in macro expression position by [@jdx](https://github.com/jdx) in [#729](https://github.com/jdx/usage/pull/729)
- **(completion)** write spec cache to private dir instead of world-writable tmp by [@jdx](https://github.com/jdx) in [#727](https://github.com/jdx/usage/pull/727)
- **(lib)** remove needless borrows in format args by [@jdx](https://github.com/jdx) in [#726](https://github.com/jdx/usage/pull/726)
- **(markdown)** preserve HTML in fenced code blocks by [@risu729](https://github.com/risu729) in [#720](https://github.com/jdx/usage/pull/720)
- **(nu)** create completion cache dir with mode 700 and fix home-dir lookup by [@jdx](https://github.com/jdx) in [#731](https://github.com/jdx/usage/pull/731)

## [3.5.5](https://github.com/jdx/usage/compare/v3.5.4..v3.5.5) - 2026-07-14

### 🐛 Bug Fixes

- **(parse)** allow hyphen-prefixed flag values by [@jdx](https://github.com/jdx) in [#715](https://github.com/jdx/usage/pull/715)

### 🧪 Testing

- invoke typescript compiler through npx package by [@jdx](https://github.com/jdx) in [#719](https://github.com/jdx/usage/pull/719)

## [3.5.4](https://github.com/jdx/usage/compare/v3.5.3..v3.5.4) - 2026-07-06

### 🐛 Bug Fixes

- **(complete)** skip unreadable files in fish shebang completion scan by [@GrantD-ADSK](https://github.com/GrantD-ADSK) in [#707](https://github.com/jdx/usage/pull/707)

### 🔍 Other Changes

- Update sponsor references for jdx.dev by [@jdx](https://github.com/jdx) in [#702](https://github.com/jdx/usage/pull/702)

### 📦️ Dependency Updates

- update rust crate itertools to 0.15 by [@renovate[bot]](https://github.com/renovate[bot]) in [#699](https://github.com/jdx/usage/pull/699)
- update rust crate tera to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#705](https://github.com/jdx/usage/pull/705)

### New Contributors

- @GrantD-ADSK made their first contribution in [#707](https://github.com/jdx/usage/pull/707)

## [3.5.3](https://github.com/jdx/usage/compare/v3.5.2..v3.5.3) - 2026-06-23

### 🐛 Bug Fixes

- **(docs)** show negated flags in cli help by [@jdx](https://github.com/jdx) in [#694](https://github.com/jdx/usage/pull/694)
- **(zsh)** preserve options for default completion by [@jdx](https://github.com/jdx) in [#693](https://github.com/jdx/usage/pull/693)

## [3.5.1](https://github.com/jdx/usage/compare/v3.5.0..v3.5.1) - 2026-06-17

### 🐛 Bug Fixes

- **(parse)** dedupe required flag validation errors by [@jdx](https://github.com/jdx) in [#685](https://github.com/jdx/usage/pull/685)
- **(zsh)** isolate generated completion options by [@jdx](https://github.com/jdx) in [#686](https://github.com/jdx/usage/pull/686)
- allow for variadic arguments to capture unknown flags as well by [@rtpg](https://github.com/rtpg) in [#676](https://github.com/jdx/usage/pull/676)

### New Contributors

- @rtpg made their first contribution in [#676](https://github.com/jdx/usage/pull/676)

## [3.5.0](https://github.com/jdx/usage/compare/v3.3.0..v3.5.0) - 2026-06-11

### 🚀 Features

- **(spec)** output KDL multiline strings for descriptions by [@gaojunran](https://github.com/gaojunran) in [#639](https://github.com/jdx/usage/pull/639)
- add sponsors command by [@jdx](https://github.com/jdx) in [#662](https://github.com/jdx/usage/pull/662)
- generate SDK for TypeScript and Python by [@gaojunran](https://github.com/gaojunran) in [#623](https://github.com/jdx/usage/pull/623)

### 🐛 Bug Fixes

- **(nushell)** use caret for invoking cmd in completion script by [@silvanshade](https://github.com/silvanshade) in [#638](https://github.com/jdx/usage/pull/638)
- **(parse)** keep inherited global flags when a subcommand re-declares them as non-global by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#649](https://github.com/jdx/usage/pull/649)
- **(parse)** union orphan aliases when merging a re-declared global flag by [@JamBalaya56562](https://github.com/JamBalaya56562) in [#659](https://github.com/jdx/usage/pull/659)
- **(zsh)** consistently single-quote choice values containing spaces by [@jdx](https://github.com/jdx) in [#635](https://github.com/jdx/usage/pull/635)
- **(zsh)** escape colons in completion insert strings by [@davidolrik](https://github.com/davidolrik) in [#670](https://github.com/jdx/usage/pull/670)
- **(zsh)** show all matches when subcommand names contain `:` by [@zeitlinger](https://github.com/zeitlinger) in [#666](https://github.com/jdx/usage/pull/666)

### 📦️ Dependency Updates

- update rust crate ctor to 0.12 by [@renovate[bot]](https://github.com/renovate[bot]) in [#625](https://github.com/jdx/usage/pull/625)
- update rust crate ctor to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#637](https://github.com/jdx/usage/pull/637)

### New Contributors

- @zeitlinger made their first contribution in [#666](https://github.com/jdx/usage/pull/666)
- @davidolrik made their first contribution in [#670](https://github.com/jdx/usage/pull/670)
- @JamBalaya56562 made their first contribution in [#659](https://github.com/jdx/usage/pull/659)
- @silvanshade made their first contribution in [#638](https://github.com/jdx/usage/pull/638)

## [3.3.0](https://github.com/jdx/usage/compare/v3.2.1..v3.3.0) - 2026-05-03

### 🚀 Features

- **(complete)** auto-completion for usage shebang scripts by [@jdx](https://github.com/jdx) in [#620](https://github.com/jdx/usage/pull/620)

## [3.2.1](https://github.com/jdx/usage/compare/v3.2.0..v3.2.1) - 2026-04-22

### 🐛 Bug Fixes

- **(zsh)** escape values without descriptions by [@david-hamilton-glean](https://github.com/david-hamilton-glean) in [#597](https://github.com/jdx/usage/pull/597)
- use CARGO_BIN_EXE_usage if set by [@kybe236](https://github.com/kybe236) in [#568](https://github.com/jdx/usage/pull/568)

### 📦️ Dependency Updates

- update rust crate ctor to 0.9 by [@renovate[bot]](https://github.com/renovate[bot]) in [#577](https://github.com/jdx/usage/pull/577)
- update rust crate ctor to 0.10 by [@renovate[bot]](https://github.com/renovate[bot]) in [#587](https://github.com/jdx/usage/pull/587)

### New Contributors

- @david-hamilton-glean made their first contribution in [#597](https://github.com/jdx/usage/pull/597)
- @kybe236 made their first contribution in [#568](https://github.com/jdx/usage/pull/568)

## [3.2.0](https://github.com/jdx/usage/compare/v3.1.0..v3.2.0) - 2026-03-23

### 🚀 Features

- Support env-backed choices with `choices env=...` by [@mustafa0x](https://github.com/mustafa0x) in [#548](https://github.com/jdx/usage/pull/548)

### 🐛 Bug Fixes

- **(zsh)** escape parentheses and brackets in completion descriptions by [@jdx](https://github.com/jdx) in [#559](https://github.com/jdx/usage/pull/559)

### New Contributors

- @mustafa0x made their first contribution in [#548](https://github.com/jdx/usage/pull/548)

## [3.1.0](https://github.com/jdx/usage/compare/v3.0.0..v3.1.0) - 2026-03-22

### 🚀 Features

- **(cli)** render all doc-related fields in --help output by [@jdx](https://github.com/jdx) in [#554](https://github.com/jdx/usage/pull/554)
- **(cli)** support reading spec from stdin via --file - by [@jdx](https://github.com/jdx) in [#555](https://github.com/jdx/usage/pull/555)

### 🐛 Bug Fixes

- **(zsh)** remove trailing space from completions and add directory slash by [@jdx](https://github.com/jdx) in [#556](https://github.com/jdx/usage/pull/556)
- use field assignment for non-exhaustive Spec in benchmarks by [@jdx](https://github.com/jdx) in [#552](https://github.com/jdx/usage/pull/552)

## [3.0.0](https://github.com/jdx/usage/compare/v2.18.2..v3.0.0) - 2026-03-13

### 🚀 Features

- **(spec)** **breaking** add support for license, before/after help metadata by [@jdx](https://github.com/jdx) in [#542](https://github.com/jdx/usage/pull/542)

### 📦️ Dependency Updates

- update rust crate roff to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#529](https://github.com/jdx/usage/pull/529)

## [2.18.2](https://github.com/jdx/usage/compare/v2.18.1..v2.18.2) - 2026-03-01

### 🐛 Bug Fixes

- **(bash,zsh)** use >| to avoid noclobber errors in tab completion by [@nkakouros](https://github.com/nkakouros) in [#524](https://github.com/jdx/usage/pull/524)

### 📦️ Dependency Updates

- update rust crate strum to 0.28 by [@renovate[bot]](https://github.com/renovate[bot]) in [#522](https://github.com/jdx/usage/pull/522)

### New Contributors

- @nkakouros made their first contribution in [#524](https://github.com/jdx/usage/pull/524)

## [2.18.1](https://github.com/jdx/usage/compare/v2.18.0..v2.18.1) - 2026-02-24

### 🐛 Bug Fixes

- **(lib)** validate choices for variadic args and flags by [@jdx](https://github.com/jdx) in [#520](https://github.com/jdx/usage/pull/520)

## [2.17.0](https://github.com/jdx/usage/compare/v2.16.2..v2.17.0) - 2026-02-16

### 🚀 Features

- Add support for nushell by [@abusch](https://github.com/abusch) in [#485](https://github.com/jdx/usage/pull/485)

### New Contributors

- @abusch made their first contribution in [#485](https://github.com/jdx/usage/pull/485)

## [2.16.2](https://github.com/jdx/usage/compare/v2.16.1..v2.16.2) - 2026-02-12

### 🐛 Bug Fixes

- **(lib)** add missing child node support to arg parser by [@jdx](https://github.com/jdx) in [#489](https://github.com/jdx/usage/pull/489)

## [2.16.1](https://github.com/jdx/usage/compare/v2.16.0..v2.16.1) - 2026-01-31

### 🐛 Bug Fixes

- **(parse)** handle variadic ellipsis inside brackets like [args...] by [@jdx](https://github.com/jdx) in [#481](https://github.com/jdx/usage/pull/481)

### 📦️ Dependency Updates

- update rust crate criterion to 0.8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#475](https://github.com/jdx/usage/pull/475)

## [2.16.0](https://github.com/jdx/usage/compare/v2.15.1..v2.16.0) - 2026-01-29

### 🚀 Features

- **(windows)** add Windows binaries and fix completion support by [@jdx](https://github.com/jdx) in [#472](https://github.com/jdx/usage/pull/472)

## [2.15.1](https://github.com/jdx/usage/compare/v2.15.0..v2.15.1) - 2026-01-28

### 🐛 Bug Fixes

- **(parse)** handle nested subcommands after default_subcommand switch by [@jdx](https://github.com/jdx) in [#469](https://github.com/jdx/usage/pull/469)

## [2.15.0](https://github.com/jdx/usage/compare/v2.14.0..v2.15.0) - 2026-01-26

### 🚀 Features

- **(parse)** add Parser builder for custom env var handling by [@jdx](https://github.com/jdx) in [#464](https://github.com/jdx/usage/pull/464)

### 🧪 Testing

- **(cli)** use fish output format for cleaner assertions by [@ilyagr](https://github.com/ilyagr) in [#461](https://github.com/jdx/usage/pull/461)

## [2.14.0](https://github.com/jdx/usage/compare/v2.13.1..v2.14.0) - 2026-01-26

### 🚀 Features

- **(lint)** add more lint checks by [@jdx](https://github.com/jdx) in [#446](https://github.com/jdx/usage/pull/446)
- add missing builder methods by [@jdx](https://github.com/jdx) in [#444](https://github.com/jdx/usage/pull/444)

### 🐛 Bug Fixes

- replace unwrap calls with proper error handling in fig.rs by [@jdx](https://github.com/jdx) in [#454](https://github.com/jdx/usage/pull/454)
- improve error messages with more context by [@jdx](https://github.com/jdx) in [#449](https://github.com/jdx/usage/pull/449)
- skip powershell test if pwsh is not installed by [@jdx](https://github.com/jdx) in [#457](https://github.com/jdx/usage/pull/457)
- match completion prefix against unescaped names by [@ilyagr](https://github.com/ilyagr) in [#460](https://github.com/jdx/usage/pull/460)

### 🚜 Refactor

- simplify Spec::merge with local macros by [@jdx](https://github.com/jdx) in [#451](https://github.com/jdx/usage/pull/451)

### 📚 Documentation

- escape generic type parameters in macro doc comments by [@jdx](https://github.com/jdx) in [#453](https://github.com/jdx/usage/pull/453)
- add rustdoc for public API functions by [@jdx](https://github.com/jdx) in [#450](https://github.com/jdx/usage/pull/450)
- add documentation to public API structs by [@jdx](https://github.com/jdx) in [#455](https://github.com/jdx/usage/pull/455)

### ⚡ Performance

- remove unnecessary clone in set_subcommand_ancestors by [@jdx](https://github.com/jdx) in [#448](https://github.com/jdx/usage/pull/448)

### 🧪 Testing

- add test coverage for untested modules by [@jdx](https://github.com/jdx) in [#447](https://github.com/jdx/usage/pull/447)

### 🔍 Other Changes

- remove commented-out trait implementations in mount.rs by [@jdx](https://github.com/jdx) in [#445](https://github.com/jdx/usage/pull/445)

### New Contributors

- @ilyagr made their first contribution in [#460](https://github.com/jdx/usage/pull/460)

## [2.13.1](https://github.com/jdx/usage/compare/v2.13.0..v2.13.1) - 2026-01-19

### 🐛 Bug Fixes

- use correct PowerShell casing in enum variant by [@jdx](https://github.com/jdx) in [#438](https://github.com/jdx/usage/pull/438)

## [2.13.0](https://github.com/jdx/usage/compare/v2.12.0..v2.13.0) - 2026-01-19

### 🚀 Features

- add spec lint command by [@jdx](https://github.com/jdx) in [#430](https://github.com/jdx/usage/pull/430)
- add PowerShell completion support by [@jdx](https://github.com/jdx) in [#431](https://github.com/jdx/usage/pull/431)

### 🐛 Bug Fixes

- replace unsafe path unwrap chains with proper error handling by [@jdx](https://github.com/jdx) in [#424](https://github.com/jdx/usage/pull/424)
- pass positional args through to executed scripts by [@jdx](https://github.com/jdx) in [#425](https://github.com/jdx/usage/pull/425)
- replace unimplemented!() with proper errors for unsupported shells by [@jdx](https://github.com/jdx) in [#432](https://github.com/jdx/usage/pull/432)

### 🚜 Refactor

- remove unused double-shebang support by [@jdx](https://github.com/jdx) in [#426](https://github.com/jdx/usage/pull/426)
- replace once_cell with std::sync::LazyLock by [@jdx](https://github.com/jdx) in [#428](https://github.com/jdx/usage/pull/428)
- improve code quality with safety and lint fixes by [@jdx](https://github.com/jdx) in [#427](https://github.com/jdx/usage/pull/427)

### ⚡ Performance

- use Arc for flag/arg keys in ParseOutput to reduce cloning by [@jdx](https://github.com/jdx) in [#422](https://github.com/jdx/usage/pull/422)

### 🔍 Other Changes

- update insta snapshots to newer format by [@jdx](https://github.com/jdx) in [#429](https://github.com/jdx/usage/pull/429)
- fix legacy inline snapshot format warnings by [@jdx](https://github.com/jdx) in [#433](https://github.com/jdx/usage/pull/433)
- replace TODO with doc comment for subcommand_lookup by [@jdx](https://github.com/jdx) in [#434](https://github.com/jdx/usage/pull/434)

## [2.12.0](https://github.com/jdx/usage/compare/v2.11.0..v2.12.0) - 2026-01-14

### 🚀 Features

- Allowing preserving double dashes for variadic args by [@alcroito](https://github.com/alcroito) in [#417](https://github.com/jdx/usage/pull/417)

### New Contributors

- @alcroito made their first contribution in [#417](https://github.com/jdx/usage/pull/417)

## [2.11.0](https://github.com/jdx/usage/compare/v2.10.0..v2.11.0) - 2025-12-31

### 🚀 Features

- add default_subcommand and restart_token for naked task completions by [@jdx](https://github.com/jdx) in [#410](https://github.com/jdx/usage/pull/410)

### 🐛 Bug Fixes

- handle --help flag in exec command for non-shell scripts by [@jdx](https://github.com/jdx) in [#409](https://github.com/jdx/usage/pull/409)

### 🧪 Testing

- add non-shell script tests by [@muzimuzhi](https://github.com/muzimuzhi) in [#406](https://github.com/jdx/usage/pull/406)

## [2.10.0](https://github.com/jdx/usage/compare/v2.9.0..v2.10.0) - 2025-12-19

### 🚀 Features

- add variadic argument improvements and builder API by [@jdx](https://github.com/jdx) in [#401](https://github.com/jdx/usage/pull/401)

### 🐛 Bug Fixes

- unhide exec command and fix docs shebang for non-shell scripts by [@jdx](https://github.com/jdx) in [#402](https://github.com/jdx/usage/pull/402)

## [2.9.0](https://github.com/jdx/usage/compare/v2.8.0..v2.9.0) - 2025-12-03

### 🚀 Features

- Support `Vec<String>` for default values of variadic flags by [@iamkroot](https://github.com/iamkroot) in [#388](https://github.com/jdx/usage/pull/388)

### 🐛 Bug Fixes

- treat count flags as repeatable by [@frederikb](https://github.com/frederikb) in [#383](https://github.com/jdx/usage/pull/383)

### New Contributors

- @frederikb made their first contribution in [#383](https://github.com/jdx/usage/pull/383)

## [2.8.0](https://github.com/jdx/usage/compare/v2.7.0..v2.8.0) - 2025-11-12

### 🚀 Features

- add examples section to markdown and manpage generation by [@jdx](https://github.com/jdx) in [#380](https://github.com/jdx/usage/pull/380)
- add examples support to spec-level by [@jdx](https://github.com/jdx) in [#382](https://github.com/jdx/usage/pull/382)

### 🐛 Bug Fixes

- allow blank comment lines in #USAGE blocks by [@jdx](https://github.com/jdx) in [#381](https://github.com/jdx/usage/pull/381)

## [2.7.0](https://github.com/jdx/usage/compare/v2.6.0..v2.7.0) - 2025-11-11

### 🚀 Features

- support bracketed header syntax by [@okuuva](https://github.com/okuuva) in [#377](https://github.com/jdx/usage/pull/377)

### 📚 Documentation

- Fix VitePress build error in markdown documentation by [@jdx](https://github.com/jdx) in [#378](https://github.com/jdx/usage/pull/378)

### 🔍 Other Changes

- integrate clap-sort to enforce alphabetical subcommand ordering by [@jdx](https://github.com/jdx) in [#370](https://github.com/jdx/usage/pull/370)

### New Contributors

- @okuuva made their first contribution in [#377](https://github.com/jdx/usage/pull/377)

## [2.6.0](https://github.com/jdx/usage/compare/v2.5.2..v2.6.0) - 2025-11-02

### 🚀 Features

- implement inline help layout with automatic text wrapping by [@jdx](https://github.com/jdx) in [#365](https://github.com/jdx/usage/pull/365)
- add manpage generation support by [@jdx](https://github.com/jdx) in [#369](https://github.com/jdx/usage/pull/369)

### 🐛 Bug Fixes

- resolve clippy warnings in test files by [@jdx](https://github.com/jdx) in [#367](https://github.com/jdx/usage/pull/367)
- prevent empty help_rendered from causing inline-empty layout by [@jdx](https://github.com/jdx) in [#368](https://github.com/jdx/usage/pull/368)

## [2.5.2](https://github.com/jdx/usage/compare/v2.5.1..v2.5.2) - 2025-10-31

### 🐛 Bug Fixes

- avoid using exec crate on windows by [@gaojunran](https://github.com/gaojunran) in [#363](https://github.com/jdx/usage/pull/363)
- support boolean literals for flag defaults by [@jdx](https://github.com/jdx) in [#364](https://github.com/jdx/usage/pull/364)

### New Contributors

- @gaojunran made their first contribution in [#363](https://github.com/jdx/usage/pull/363)

## [2.5.1](https://github.com/jdx/usage/compare/v2.5.0..v2.5.1) - 2025-10-26

### 🐛 Bug Fixes

- pass global flags to mount commands during completion by [@jdx](https://github.com/jdx) in [#354](https://github.com/jdx/usage/pull/354)

### 🧪 Testing

- add comprehensive test for default="" behavior by [@jdx](https://github.com/jdx) in [#357](https://github.com/jdx/usage/pull/357)

## [2.5.0](https://github.com/jdx/usage/compare/v2.4.0..v2.5.0) - 2025-10-25

### 🚀 Features

- Print default values if specified by [@iamkroot](https://github.com/iamkroot) in [#350](https://github.com/jdx/usage/pull/350)

### 🐛 Bug Fixes

- add fallback for shell by [@MeanderingProgrammer](https://github.com/MeanderingProgrammer) in [#347](https://github.com/jdx/usage/pull/347)
- complete descriptions serialized as string instead of bool by [@iamkroot](https://github.com/iamkroot) in [#349](https://github.com/jdx/usage/pull/349)

### 📦️ Dependency Updates

- update rust crate ctor to 0.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#352](https://github.com/jdx/usage/pull/352)

### New Contributors

- @iamkroot made their first contribution in [#350](https://github.com/jdx/usage/pull/350)

## [2.4.0](https://github.com/jdx/usage/compare/v2.3.2..v2.4.0) - 2025-10-21

### 🚀 Features

- add env attribute support for flags by [@jdx](https://github.com/jdx) in [#336](https://github.com/jdx/usage/pull/336)
- add env attribute support for args by [@jdx](https://github.com/jdx) in [#346](https://github.com/jdx/usage/pull/346)

### 🐛 Bug Fixes

- handle colons in zsh completions without description by [@MeanderingProgrammer](https://github.com/MeanderingProgrammer) in [#341](https://github.com/jdx/usage/pull/341)

### New Contributors

- @MeanderingProgrammer made their first contribution in [#341](https://github.com/jdx/usage/pull/341)

## [2.3.2](https://github.com/jdx/usage/compare/v2.3.1..v2.3.2) - 2025-09-29

### 🐛 Bug Fixes

- **(zsh)** compdef ordering by [@jdx](https://github.com/jdx) in [#335](https://github.com/jdx/usage/pull/335)

## [2.3.1](https://github.com/jdx/usage/compare/v2.3.0..v2.3.1) - 2025-09-28

### 🐛 Bug Fixes

- issues with very large specs by [@jdx](https://github.com/jdx) in [#330](https://github.com/jdx/usage/pull/330)

## [2.3.0](https://github.com/jdx/usage/compare/v2.2.2..v2.3.0) - 2025-09-28

### 🚀 Features

- add @generated comments to all generators by [@jdx](https://github.com/jdx) in [#310](https://github.com/jdx/usage/pull/310)

### 🐛 Bug Fixes

- **(completions)** ignore aliases and functions named usage (2nd attempt) by [@risu729](https://github.com/risu729) in [#304](https://github.com/jdx/usage/pull/304)
- use temp files to avoid 'argument list too long' error in shell completions by [@jdx](https://github.com/jdx) in [#329](https://github.com/jdx/usage/pull/329)

### 📦️ Dependency Updates

- update rust crate ctor to 0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#327](https://github.com/jdx/usage/pull/327)

## [2.2.2](https://github.com/jdx/usage/compare/v2.2.1..v2.2.2) - 2025-07-16

### ◀️ Revert

- Revert "fix(completions): ignore aliases and functions named usage" by [@jdx](https://github.com/jdx) in [#301](https://github.com/jdx/usage/pull/301)

## [2.2.1](https://github.com/jdx/usage/compare/v2.2.0..v2.2.1) - 2025-07-16

### 🐛 Bug Fixes

- **(completions)** ignore aliases and functions named usage by [@risu729](https://github.com/risu729) in [#300](https://github.com/jdx/usage/pull/300)

## [2.2.0](https://github.com/jdx/usage/compare/v2.1.1..v2.2.0) - 2025-07-11

### 🚀 Features

- Generalize bash command to support bash/zsh/fish by [@NorthIsUp](https://github.com/NorthIsUp) in [#280](https://github.com/jdx/usage/pull/280)

### 🐛 Bug Fixes

- fall back to listing files on unknown completions by [@jdx](https://github.com/jdx) in [#296](https://github.com/jdx/usage/pull/296)

### 🔍 Other Changes

- clippy by [@jdx](https://github.com/jdx) in [f6d5e38](https://github.com/jdx/usage/commit/f6d5e381d902574ad2a9ebf8366bcdfa17098593)

### New Contributors

- @NorthIsUp made their first contribution in [#280](https://github.com/jdx/usage/pull/280)

## [2.1.0](https://github.com/jdx/usage/compare/v2.0.7..v2.1.0) - 2025-04-26

### 🚀 Features

- use ellipsis character by [@jdx](https://github.com/jdx) in [#269](https://github.com/jdx/usage/pull/269)

## [2.0.7](https://github.com/jdx/usage/compare/v2.0.6..v2.0.7) - 2025-03-24

### 🐛 Bug Fixes

- implement short flag chaining and update flag handling logic by [@aroemen](https://github.com/aroemen) in [#258](https://github.com/jdx/usage/pull/258)

### 🔍 Other Changes

- updated deps by [@jdx](https://github.com/jdx) in [7a498e6](https://github.com/jdx/usage/commit/7a498e60e90420af8bec0e97ddbc9f69fdbcd8d5)

### New Contributors

- @aroemen made their first contribution in [#258](https://github.com/jdx/usage/pull/258)

## [2.0.6](https://github.com/jdx/usage/compare/v2.0.5..v2.0.6) - 2025-03-18

### 🐛 Bug Fixes

- **(lib)** make ParseValue cloneable by [@risu729](https://github.com/risu729) in [#252](https://github.com/jdx/usage/pull/252)

### New Contributors

- @risu729 made their first contribution in [#252](https://github.com/jdx/usage/pull/252)

## [2.0.5](https://github.com/jdx/usage/compare/v2.0.4..v2.0.5) - 2025-02-16

### 🐛 Bug Fixes

- 2 bugs with flags and var=#true by [@jdx](https://github.com/jdx) in [#235](https://github.com/jdx/usage/pull/235)

## [2.0.3](https://github.com/jdx/usage/compare/v2.0.0..v2.0.3) - 2025-01-10

### 🐛 Bug Fixes

- add v1-fallback for kdl by [@jdx](https://github.com/jdx) in [9516e15](https://github.com/jdx/usage/commit/9516e15d53c0769a1227ec4ab37e0622b4e7bead)

### ◀️ Revert

- Revert "fix: add v1-fallback for kdl" by [@jdx](https://github.com/jdx) in [ef98628](https://github.com/jdx/usage/commit/ef98628658cb3adcc3284aa341b70329743fa3da)
- Revert "chore: attempt to fix kdl v1-fallback" by [@jdx](https://github.com/jdx) in [c440c2a](https://github.com/jdx/usage/commit/c440c2a4fb843da0670b72f0b6c233602d7c9066)

### 🔍 Other Changes

- configure render:fig task by [@jdx](https://github.com/jdx) in [f744199](https://github.com/jdx/usage/commit/f744199b53de9272cf62ab6c760c9da1239fa626)
- fix fig syntax rendering by [@jdx](https://github.com/jdx) in [2b2d301](https://github.com/jdx/usage/commit/2b2d30104280c64854b78d829547a5d3fa8694df)
- attempt to fix kdl v1-fallback by [@jdx](https://github.com/jdx) in [8c0a2c6](https://github.com/jdx/usage/commit/8c0a2c698e51f382888dfa2bc170bb9035df1173)
- bump by [@jdx](https://github.com/jdx) in [bdc1dfb](https://github.com/jdx/usage/commit/bdc1dfb2c6f12466cad102f1a7b06f30b32ef05e)
- bump by [@jdx](https://github.com/jdx) in [6a468df](https://github.com/jdx/usage/commit/6a468df654ce2e7a9fad1de52a279be74268fbbf)

## [2.0.0](https://github.com/jdx/usage/compare/v1.7.4..v2.0.0) - 2025-01-10

### 🚀 Features

- **breaking** kdl 2.0 by [@jdx](https://github.com/jdx) in [#218](https://github.com/jdx/usage/pull/218)

### 🐛 Bug Fixes

- **(fish)** remove deprecated completion option by [@jdx](https://github.com/jdx) in [#217](https://github.com/jdx/usage/pull/217)
- make compatible with ancient bash by [@jdx](https://github.com/jdx) in [9e76a17](https://github.com/jdx/usage/commit/9e76a17e433fde50d15c3250aef693f378c17efc)

### 📚 Documentation

- add source_code_link_template example by [@jdx](https://github.com/jdx) in [cb1f7b4](https://github.com/jdx/usage/commit/cb1f7b4b0bacd66b0928b291d3e58fc3c93d18a3)

### 🔍 Other Changes

- upgraded itertools by [@jdx](https://github.com/jdx) in [b3cb03a](https://github.com/jdx/usage/commit/b3cb03a5319e22672ff1e87500b861f7af47b157)

### 📦️ Dependency Updates

- update dependency @withfig/autocomplete to v2.690.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#214](https://github.com/jdx/usage/pull/214)

## [1.7.4](https://github.com/jdx/usage/compare/v1.7.3..v1.7.4) - 2024-12-21

### 🔍 Other Changes

- expose spec.merge method by [@jdx](https://github.com/jdx) in [6de998c](https://github.com/jdx/usage/commit/6de998c00ec15b5bca70bbd46cb5700d9e620861)

## [1.7.3](https://github.com/jdx/usage/compare/v1.7.2..v1.7.3) - 2024-12-21

### 🔍 Other Changes

- Better fig generation to avoid linter from complaining by [@miguelmig](https://github.com/miguelmig) in [#208](https://github.com/jdx/usage/pull/208)

## [1.7.2](https://github.com/jdx/usage/compare/v1.7.1..v1.7.2) - 2024-12-18

### 🐛 Bug Fixes

- clean up double_dash rendering by [@jdx](https://github.com/jdx) in [eac7db8](https://github.com/jdx/usage/commit/eac7db8a68ded04f6c2260fe68a5bba2867a3a5d)

## [1.7.1](https://github.com/jdx/usage/compare/v1.7.0..v1.7.1) - 2024-12-18

### 🐛 Bug Fixes

- completions with descriptions splitting by [@jdx](https://github.com/jdx) in [5e72f3b](https://github.com/jdx/usage/commit/5e72f3bcda74b3b05a0b3362cfc7a39a15c53146)
- snake_case double_dash options by [@jdx](https://github.com/jdx) in [92d4dcc](https://github.com/jdx/usage/commit/92d4dccdfa922df5b030eaf6ed8197c9075ff1b2)

### 🧪 Testing

- added test case for completer with description by [@jdx](https://github.com/jdx) in [441bfa9](https://github.com/jdx/usage/commit/441bfa9b30c0026252202784f3aad1ce9bd7baf0)

## [1.7.0](https://github.com/jdx/usage/compare/v1.6.0..v1.7.0) - 2024-12-18

### 🚀 Features

- added double_dash option to args by [@jdx](https://github.com/jdx) in [#202](https://github.com/jdx/usage/pull/202)

### 🐛 Bug Fixes

- allow overriding `usage` in case of conflict by [@jdx](https://github.com/jdx) in [#198](https://github.com/jdx/usage/pull/198)
- join code fences if they are right next to each other by [@jdx](https://github.com/jdx) in [#200](https://github.com/jdx/usage/pull/200)
- default cmd help types by [@jdx](https://github.com/jdx) in [#203](https://github.com/jdx/usage/pull/203)
- make --include-bash-completion-lib work by [@jdx](https://github.com/jdx) in [c833bb4](https://github.com/jdx/usage/commit/c833bb4493d55dd23278ded7f3a1769e8aa448e5)

### 🔍 Other Changes

- pin kdl-rs by [@jdx](https://github.com/jdx) in [7feeb24](https://github.com/jdx/usage/commit/7feeb2403d8055232e3c7a828c8ffe56052d2063)

## [1.6.0](https://github.com/jdx/usage/compare/v1.5.3..v1.6.0) - 2024-12-14

### 🚀 Features

- feature for automatically adding code fences by [@jdx](https://github.com/jdx) in [#197](https://github.com/jdx/usage/pull/197)

### 🐛 Bug Fixes

- make bash_completion optional by [@jdx](https://github.com/jdx) in [6705de4](https://github.com/jdx/usage/commit/6705de473fbd2207be2f933c051a48188029b069)

## [1.5.3](https://github.com/jdx/usage/compare/v1.5.2..v1.5.3) - 2024-12-13

### 🐛 Bug Fixes

- bash completion escape by [@jdx](https://github.com/jdx) in [ce80f20](https://github.com/jdx/usage/commit/ce80f207b609f251515ba0889844cd694ed6f820)

### 🧪 Testing

- snapshots by [@jdx](https://github.com/jdx) in [d15bd90](https://github.com/jdx/usage/commit/d15bd90af4d67440219182c287959013ca56b8d3)

## [1.5.2](https://github.com/jdx/usage/compare/v1.5.1..v1.5.2) - 2024-12-12

### 🐛 Bug Fixes

- remove debug @usage by [@jdx](https://github.com/jdx) in [8178c97](https://github.com/jdx/usage/commit/8178c97f3004bcacb4827083c5cb46fa23bff64e)

## [1.5.1](https://github.com/jdx/usage/compare/v1.5.0..v1.5.1) - 2024-12-12

### 🔍 Other Changes

- remove submodule by [@jdx](https://github.com/jdx) in [5922490](https://github.com/jdx/usage/commit/5922490244dd43f7e7852aa5be8eef3c549671de)

## [1.5.0](https://github.com/jdx/usage/compare/v1.4.2..v1.5.0) - 2024-12-12

### 🚀 Features

- descriptions in completions by [@jdx](https://github.com/jdx) in [ef73a40](https://github.com/jdx/usage/commit/ef73a40be990a611df13bb9f662fb5d1e1538651)

## [1.4.2](https://github.com/jdx/usage/compare/v1.4.1..v1.4.2) - 2024-12-12

### 🐛 Bug Fixes

- handle colons in bash completions by [@jdx](https://github.com/jdx) in [240ea41](https://github.com/jdx/usage/commit/240ea418e6bcadfacca70a14670cd10de1086cbe)
- handle colons in zsh completions by [@jdx](https://github.com/jdx) in [455b6f7](https://github.com/jdx/usage/commit/455b6f7435d07c6a9a2c20d82584da96c5ae5933)

### 🧪 Testing

- snapshots by [@jdx](https://github.com/jdx) in [4ab650f](https://github.com/jdx/usage/commit/4ab650f1e4b6bf35491f538f99d42a121702f173)

### 🔍 Other Changes

- add bash-completions to lib by [@jdx](https://github.com/jdx) in [8450ff7](https://github.com/jdx/usage/commit/8450ff7c15149d926a948c6f291b2d727bb607ce)

## [1.4.1](https://github.com/jdx/usage/compare/v1.4.0..v1.4.1) - 2024-12-10

### 🐛 Bug Fixes

- bug when "about" is empty by [@jdx](https://github.com/jdx) in [1db423b](https://github.com/jdx/usage/commit/1db423b356510ab03023ed6348ca783b1a02a31e)
- join var=true args with shell_words::join by [@jdx](https://github.com/jdx) in [#190](https://github.com/jdx/usage/pull/190)

## [1.4.0](https://github.com/jdx/usage/compare/v1.3.5..v1.4.0) - 2024-12-09

### 🚀 Features

- `usage g json` by [@jdx](https://github.com/jdx) in [#184](https://github.com/jdx/usage/pull/184)

### 🐛 Bug Fixes

- bug with completing default args/flags by [@jdx](https://github.com/jdx) in [#185](https://github.com/jdx/usage/pull/185)
- added completes to string output by [@jdx](https://github.com/jdx) in [#186](https://github.com/jdx/usage/pull/186)
- added completes to cmds by [@jdx](https://github.com/jdx) in [f421d9e](https://github.com/jdx/usage/commit/f421d9e5b8a88eae70914ff0be44bee824dc0aa1)

## [1.3.5](https://github.com/jdx/usage/compare/v1.3.4..v1.3.5) - 2024-12-09

### 🔍 Other Changes

- bump to miette-7 by [@jdx](https://github.com/jdx) in [#21](https://github.com/jdx/usage/pull/21)

## [1.3.4](https://github.com/jdx/usage/compare/v1.3.3..v1.3.4) - 2024-12-03

### 🔍 Other Changes

- added shellcheck for bash completion file by [@jdx](https://github.com/jdx) in [#176](https://github.com/jdx/usage/pull/176)
- pin kdl below 4.7 by [@jdx](https://github.com/jdx) in [045c9cf](https://github.com/jdx/usage/commit/045c9cf7edc6b9764fd9a794afbbde5b21ddba76)

## [1.3.3](https://github.com/jdx/usage/compare/v1.3.2..v1.3.3) - 2024-11-22

### 🐛 Bug Fixes

- unset arg/flag required if default provided by [@jdx](https://github.com/jdx) in [#175](https://github.com/jdx/usage/pull/175)

### 🔍 Other Changes

- added shellcheck disable comment for bash completion by [@jdx](https://github.com/jdx) in [7e1da8f](https://github.com/jdx/usage/commit/7e1da8fabc78d94f752c59b09bb83e4b18ec0bfe)

## [1.3.2](https://github.com/jdx/usage/compare/v1.3.1..v1.3.2) - 2024-11-16

### 🐛 Bug Fixes

- space-separate multi-args by [@jdx](https://github.com/jdx) in [4054034](https://github.com/jdx/usage/commit/4054034bb12414fd179c17a105855e86544d497a)

## [1.3.1](https://github.com/jdx/usage/compare/v1.3.0..v1.3.1) - 2024-11-14

### 🐛 Bug Fixes

- **(fish)** cache usage spec in global by [@jdx](https://github.com/jdx) in [0b06c6c](https://github.com/jdx/usage/commit/0b06c6c5c4e7f30a97f5102faff302fa3e3c62e0)
- show full path for file completions by [@jdx](https://github.com/jdx) in [eb18a91](https://github.com/jdx/usage/commit/eb18a91bb0e2245d1946ab89cdb9316da54d76f8)

## [1.3.0](https://github.com/jdx/usage/compare/v1.2.0..v1.3.0) - 2024-11-10

### 🚀 Features

- min_usage_version by [@jdx](https://github.com/jdx) in [#166](https://github.com/jdx/usage/pull/166)

### 🐛 Bug Fixes

- **(fig)** better generate spec for fig mount commands by [@miguelmig](https://github.com/miguelmig) in [#165](https://github.com/jdx/usage/pull/165)
- completions for bins with dashes by [@jdx](https://github.com/jdx) in [adbb347](https://github.com/jdx/usage/commit/adbb3478b86a4eede4f9812c73fc547f13f00842)
- bash script with snake case escapes by [@jdx](https://github.com/jdx) in [4e5ba4a](https://github.com/jdx/usage/commit/4e5ba4a6fa9d3adfe04c27a24b489c15af94ef69)

## [1.2.0](https://github.com/jdx/usage/compare/v1.1.1..v1.2.0) - 2024-11-05

### 🚀 Features

- added cache-key to generated completions by [@jdx](https://github.com/jdx) in [#159](https://github.com/jdx/usage/pull/159)

### 🐛 Bug Fixes

- require --file or --usage-cmd on `usage g completion` by [@jdx](https://github.com/jdx) in [3cae2ae](https://github.com/jdx/usage/commit/3cae2ae4a1ad6a97358bb49d9d0f3e15c65feb40)

## [1.1.1](https://github.com/jdx/usage/compare/v1.0.1..v1.1.1) - 2024-11-04

### 🚀 Features

- added completions for usage-cli itself by [@jdx](https://github.com/jdx) in [#151](https://github.com/jdx/usage/pull/151)

### 🐛 Bug Fixes

- pass exit codes with `usage bash` and `usage exec` by [@jdx](https://github.com/jdx) in [#152](https://github.com/jdx/usage/pull/152)
- tweaks to fig completions by [@jdx](https://github.com/jdx) in [#153](https://github.com/jdx/usage/pull/153)

### 🔍 Other Changes

- Add fig generate completion subcommand by [@miguelmig](https://github.com/miguelmig) in [#148](https://github.com/jdx/usage/pull/148)
- fix cli assets by [@jdx](https://github.com/jdx) in [ab8c6a0](https://github.com/jdx/usage/commit/ab8c6a0a14af1d4ec829660183ec58605afa33c7)

## [1.0.1](https://github.com/jdx/usage/compare/v1.0.0..v1.0.1) - 2024-10-31

### 🐛 Bug Fixes

- allow calling `usage g completion -f` by [@jdx](https://github.com/jdx) in [#143](https://github.com/jdx/usage/pull/143)

## [0.12.1](https://github.com/jdx/usage/compare/v0.12.0..v0.12.1) - 2024-10-27

### 🐛 Bug Fixes

- added backticks around source code link by [@jdx](https://github.com/jdx) in [53121fa](https://github.com/jdx/usage/commit/53121fabc8bcb3603474b0864a6f9add592bcabf)
- bug with missing source code template by [@jdx](https://github.com/jdx) in [3e3e303](https://github.com/jdx/usage/commit/3e3e30389a9c508b30f00c3751152ea51d2fc8fa)

## [0.12.0](https://github.com/jdx/usage/compare/v0.11.1..v0.12.0) - 2024-10-27

### 🚀 Features

- added source code links by [@jdx](https://github.com/jdx) in [6bc9c84](https://github.com/jdx/usage/commit/6bc9c84fc7a6efaf09e30af75925488f761834bd)

### 🐛 Bug Fixes

- use prettier-compatible md list syntax by [@jdx](https://github.com/jdx) in [2726bf2](https://github.com/jdx/usage/commit/2726bf22e7c4fabb48322b58813ff50bda698fe5)

## [0.11.1](https://github.com/jdx/usage/compare/v0.11.0..v0.11.1) - 2024-10-25

### 🐛 Bug Fixes

- fixed default arg/flags by [@jdx](https://github.com/jdx) in [#135](https://github.com/jdx/usage/pull/135)
- read choices from clap args by [@jdx](https://github.com/jdx) in [#136](https://github.com/jdx/usage/pull/136)

## [0.11.0](https://github.com/jdx/usage/compare/v0.10.0..v0.11.0) - 2024-10-14

### 🚀 Features

- support single quotes in zsh descriptions by [@jasisk](https://github.com/jasisk) in [#128](https://github.com/jdx/usage/pull/128)
- render help in cli parsing by [@jdx](https://github.com/jdx) in [7c49fcb](https://github.com/jdx/usage/commit/7c49fcba4567da7ad8c7af9c4bb72a7c276a4a57)
- implemented more cli help for args/flags/subcommands by [@jdx](https://github.com/jdx) in [669f44e](https://github.com/jdx/usage/commit/669f44ea0459f997444c46ebfac1f42c00e210b4)

### 🐛 Bug Fixes

- bug with help and args by [@jdx](https://github.com/jdx) in [6c615f9](https://github.com/jdx/usage/commit/6c615f9f8b1c6798fcba3ed88890b2891505c6ec)
- allow building without docs feature by [@jdx](https://github.com/jdx) in [212f96c](https://github.com/jdx/usage/commit/212f96ccb118f393ed6d5141996e02ec3e3630d9)

### 🔍 Other Changes

- remove dbg by [@jdx](https://github.com/jdx) in [cb6042c](https://github.com/jdx/usage/commit/cb6042cfcfec8b93b162361f5045eb94054316b8)

### New Contributors

- @jasisk made their first contribution in [#128](https://github.com/jdx/usage/pull/128)

## [0.10.0](https://github.com/jdx/usage/compare/v0.9.0..v0.10.0) - 2024-10-12

### 🚀 Features

- basic `--help` support by [@jdx](https://github.com/jdx) in [394df50](https://github.com/jdx/usage/commit/394df50623de7d497de47975267a4b7ec9377e70)

### 🔍 Other Changes

- debug output by [@jdx](https://github.com/jdx) in [53a4fe4](https://github.com/jdx/usage/commit/53a4fe4c155115e15dfe066844d83aa66c9bab83)

## [0.9.0](https://github.com/jdx/usage/compare/v0.8.4..v0.9.0) - 2024-10-12

### 🚀 Features

- put aliases in backticks by [@jdx](https://github.com/jdx) in [36b527f](https://github.com/jdx/usage/commit/36b527f8aaa9c64aadfb7dce06243625b28e091e)

### 🐛 Bug Fixes

- make `usage -v` work by [@jdx](https://github.com/jdx) in [caabb0f](https://github.com/jdx/usage/commit/caabb0f92f744bd1bcd0e1321c27649861b8ccea)
- remove quotes in zsh descriptions by [@jdx](https://github.com/jdx) in [dba5fd8](https://github.com/jdx/usage/commit/dba5fd8ec4f08938ff6fc127f3542ef48deb8ca2)

## [0.8.4](https://github.com/jdx/usage/compare/v0.8.3..v0.8.4) - 2024-09-29

### 🐛 Bug Fixes

- capitalize ARGS/FLAGS in md docs by [@jdx](https://github.com/jdx) in [3a314d5](https://github.com/jdx/usage/commit/3a314d5bcb7a1552a4cf2e833bd81b35a7e9e514)
- move usage out of header by [@jdx](https://github.com/jdx) in [9a43a72](https://github.com/jdx/usage/commit/9a43a72ae26606cc9c03ee718627c1a6636d77f2)

## [0.8.3](https://github.com/jdx/usage/compare/v0.8.2..v0.8.3) - 2024-09-28

### 🐛 Bug Fixes

- minor whitespace bug in md output by [@jdx](https://github.com/jdx) in [dcced73](https://github.com/jdx/usage/commit/dcced7300a3abfd2cde2eee2879d27fa30b50694)
- added aliases to command info by [@jdx](https://github.com/jdx) in [ac745d6](https://github.com/jdx/usage/commit/ac745d66215566500faa684b93192392bf307521)
- tweak usage output by [@jdx](https://github.com/jdx) in [c488b76](https://github.com/jdx/usage/commit/c488b76249c6ab6eb022cc022567faed82332074)
- make html_encode optional by [@jdx](https://github.com/jdx) in [cc629ee](https://github.com/jdx/usage/commit/cc629ee36acbbd2fe9a4e69c4b3216334f356739)

## [0.8.2](https://github.com/jdx/usage/compare/v0.8.1..v0.8.2) - 2024-09-28

### 🐛 Bug Fixes

- whitespace in md generation by [@jdx](https://github.com/jdx) in [3cb7769](https://github.com/jdx/usage/commit/3cb776920cd9bd18693cdc0e547b98b0efd25aca)
- escape html in md by [@jdx](https://github.com/jdx) in [a691143](https://github.com/jdx/usage/commit/a6911436156c15246c69ea66e62e2745e419b813)
- more work on html encoding md by [@jdx](https://github.com/jdx) in [b5cb342](https://github.com/jdx/usage/commit/b5cb342fa79ac70bd2723c026f3184021e5ae3ac)

## [0.8.1](https://github.com/jdx/usage/compare/v0.8.0..v0.8.1) - 2024-09-28

### 🐛 Bug Fixes

- improving md generation by [@jdx](https://github.com/jdx) in [#117](https://github.com/jdx/usage/pull/117)

## [0.8.0](https://github.com/jdx/usage/compare/v0.7.4..v0.8.0) - 2024-09-27

### 🚀 Features

- basic support for markdown generation in lib by [@jdx](https://github.com/jdx) in [de004c8](https://github.com/jdx/usage/commit/de004c87890bda993288503fe49e02b342c72487)

## [0.7.1](https://github.com/jdx/usage/compare/v0.7.0..v0.7.1) - 2024-09-27

### 🐛 Bug Fixes

- fail parsing if required args/flags not found by [@jdx](https://github.com/jdx) in [409145a](https://github.com/jdx/usage/commit/409145ae5db937bffa121e63f00f8f827c49b294)

## [0.7.0](https://github.com/jdx/usage/compare/v0.6.0..v0.7.0) - 2024-09-27

### 🚀 Features

- implemented choices for args/flags by [@jdx](https://github.com/jdx) in [#107](https://github.com/jdx/usage/pull/107)

### 🔍 Other Changes

- clean up pub exports by [@jdx](https://github.com/jdx) in [9996ab8](https://github.com/jdx/usage/commit/9996ab8ca041d27a0754096fe7b04ebd3958431b)

## [0.6.0](https://github.com/jdx/usage/compare/v0.5.1..v0.6.0) - 2024-09-26

### 🚀 Features

- negate by [@jdx](https://github.com/jdx) in [5d1b817](https://github.com/jdx/usage/commit/5d1b817d143227a03651502b7671c9b2853c92eb)
- negate by [@jdx](https://github.com/jdx) in [16f754d](https://github.com/jdx/usage/commit/16f754d1925c561198291b304cbf80c9ab2a4dee)
- mount by [@jdx](https://github.com/jdx) in [99530f4](https://github.com/jdx/usage/commit/99530f4682140e2b64f2625d844b840925e3d6ae)

### 🐛 Bug Fixes

- remove debug statements by [@jdx](https://github.com/jdx) in [664b592](https://github.com/jdx/usage/commit/664b592f4d8f7b96f24d3bb2ca2803df36fda512)
- export SpecMount by [@jdx](https://github.com/jdx) in [b44c4f1](https://github.com/jdx/usage/commit/b44c4f15c77dee10e59c136b52f52a844f4ee655)

## [0.5.1](https://github.com/jdx/usage/compare/v0.5.0..v0.5.1) - 2024-09-25

### 🐛 Bug Fixes

- bail instead of panic on CLI parse error by [@jdx](https://github.com/jdx) in [b935cca](https://github.com/jdx/usage/commit/b935ccae9a442378c71182293cd24380fdadf744)

## [0.5.0](https://github.com/jdx/usage/compare/v0.4.0..v0.5.0) - 2024-09-25

### 🚀 Features

- added .as_env() to CLI parser by [@jdx](https://github.com/jdx) in [b1f6617](https://github.com/jdx/usage/commit/b1f66179b70a4bcdc6792add24a7b62e1afdd81d)
- added Spec::parse_script fn by [@jdx](https://github.com/jdx) in [124a705](https://github.com/jdx/usage/commit/124a7050c6b1b5bb502049204556b74b6e8a4b71)

## [0.4.0](https://github.com/jdx/usage/compare/v0.3.1..v0.4.0) - 2024-09-25

### 🚀 Features

- add comment syntax for file scripts by [@jdx](https://github.com/jdx) in [ee75493](https://github.com/jdx/usage/commit/ee7549303a0cf63c5da8257287be21d0af85ce86)

### 🐛 Bug Fixes

- tweak comment syntax by [@jdx](https://github.com/jdx) in [dfff6e2](https://github.com/jdx/usage/commit/dfff6e2daaafb47200a32d4654482beabbe2f343)

## [0.3.1](https://github.com/jdx/usage/compare/v0.3.0..v0.3.1) - 2024-08-28

### 🐛 Bug Fixes

- make shebang scripts work with comments by [@jdx](https://github.com/jdx) in [9eb2a64](https://github.com/jdx/usage/commit/9eb2a64ff0e3c463f53fe0c283bbb932e5b3dd77)

## [0.3.0](https://github.com/jdx/usage/compare/v0.2.1..v0.3.0) - 2024-05-26

### 🚀 Features

- complete descriptions by [@jdx](https://github.com/jdx) in [a8afca7](https://github.com/jdx/usage/commit/a8afca7d6ad773431acfde8280e9dfb2884ef4e0)

## [0.2.1](https://github.com/jdx/usage/compare/v0.2.0..v0.2.1) - 2024-05-25

### 🔍 Other Changes

- updated deps by [@jdx](https://github.com/jdx) in [a457da9](https://github.com/jdx/usage/commit/a457da9ccec4890d63f3ab8e2215e51e64fd2425)

### 📦️ Dependency Updates

- update rust crate xx to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#64](https://github.com/jdx/usage/pull/64)

## [0.2.0](https://github.com/jdx/usage/compare/v0.1.18..v0.2.0) - 2024-05-12

### 🚀 Features

- **(exec)** added `usage exec` command by [@jdx](https://github.com/jdx) in [#51](https://github.com/jdx/usage/pull/51)

### 🐛 Bug Fixes

- rust beta warning by [@jdx](https://github.com/jdx) in [8ba775e](https://github.com/jdx/usage/commit/8ba775e02daef37193fa0f43d59f4a4ad3081056)

### 🚜 Refactor

- created reusuable CLI parse function by [@jdx](https://github.com/jdx) in [8bc895a](https://github.com/jdx/usage/commit/8bc895a02ba6c7df32d47d0847b5b1985a2dbfdb)

### 📚 Documentation

- set GA by [@jdx](https://github.com/jdx) in [1a786c3](https://github.com/jdx/usage/commit/1a786c354a6e3f147453d8e6f38fb3916d21f889)

### 🔍 Other Changes

- bump xx by [@jdx](https://github.com/jdx) in [c1bb0bb](https://github.com/jdx/usage/commit/c1bb0bb1c7600cf1ccb788c2d17651f6e93adf01)

### 📦️ Dependency Updates

- update rust crate xx to 0.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#59](https://github.com/jdx/usage/pull/59)

## [0.1.17](https://github.com/jdx/usage/compare/v0.1.16..v0.1.17) - 2024-03-17

### 🔍 Other Changes

- bump release by [@jdx](https://github.com/jdx) in [3fa016a](https://github.com/jdx/usage/commit/3fa016a266753e9e5ebeb81eed61c74ced46e5cb)

## [0.1.16](https://github.com/jdx/usage/compare/v0.1.9..v0.1.16) - 2024-03-17

### 🚜 Refactor

- move usage-lib into its own dir by [@jdx](https://github.com/jdx) in [37e2379](https://github.com/jdx/usage/commit/37e2379122f123a85c4888e6efa1f62c631ac013)

### 🔍 Other Changes

- added author field by [@jdx](https://github.com/jdx) in [b0e815a](https://github.com/jdx/usage/commit/b0e815a72bf4bfad6659a909a058cd86b7f9d56d)
- fixing cargo metadata by [@jdx](https://github.com/jdx) in [64f19d7](https://github.com/jdx/usage/commit/64f19d7d40de0f897ccd22c07cd72e74b98b435f)
- bump version to try another release by [@jdx](https://github.com/jdx) in [badf251](https://github.com/jdx/usage/commit/badf251feb7fe86d763e4458261060b81f85fe7e)
- set metadata for usage-lib dependency by [@jdx](https://github.com/jdx) in [7e3538a](https://github.com/jdx/usage/commit/7e3538a304372c8d010386e22d39c02c9319d297)
- bump version to try another release by [@jdx](https://github.com/jdx) in [032f686](https://github.com/jdx/usage/commit/032f6860f569874e8ca2928f7db367191a8e69b3)
- bump release by [@jdx](https://github.com/jdx) in [4f3e3ea](https://github.com/jdx/usage/commit/4f3e3ea284968006e677402bd78afd3c592698b4)
- bump release by [@jdx](https://github.com/jdx) in [58be1c4](https://github.com/jdx/usage/commit/58be1c40f45fa86d1d8c6c6e58cbec85451c0d40)
- bump release by [@jdx](https://github.com/jdx) in [cd92e36](https://github.com/jdx/usage/commit/cd92e366ee60d9ea2cc6b43f9dadc7f27c0dd63e)

### 📦️ Dependency Updates

- update rust crate heck to v0.5.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#30](https://github.com/jdx/usage/pull/30)

## [0.1.8](https://github.com/jdx/usage/compare/v0.1.7..v0.1.8) - 2024-02-10

### 🐛 Bug Fixes

- fix binstall by [@jdx](https://github.com/jdx) in [a3b4513](https://github.com/jdx/usage/commit/a3b45132dd4b9f6b4d7a1ae224de455f28de75dd)

<!-- generated by git-cliff -->
