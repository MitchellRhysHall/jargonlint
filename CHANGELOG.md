# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/MitchellRhysHall/jargonlint/compare/v0.2.0...v0.2.1) - 2026-11-30

### Other

- *(crate)* reword crates.io description

## [0.2.0](https://github.com/MitchellRhysHall/jargonlint/compare/v0.1.1...v0.2.0) - 2026-11-30

### Added

- *(prune)* rename --places to --uses
- *(prune)* mark each use as text or a name
- *(prune)* drop words whose base form is allowed
- *(prune)* drop words used only in matching files
- *(prune)* add a dry run that keeps the config
- *(prune)* list the places that use each word to drop
- *(walk)* add a gitignore config key
- *(init)* write a starter config with the base words
- *(assets)* add the 12dicts base word list
- *(prune)* drop words by syllable count
- *(config)* validate config values with garde
- *(cli)* add --longer-than filter to prune
- *(cli)* add prune subcommand to cull rare allowed words

### Fixed

- *(text)* drop sentences with no letter at a sentence end
- *(syllables)* keep the least count for dictionary words
- *(text)* harden the regex prose pass for any file type

### Other

- *(readme)* drop the build failure sentence
- *(readme)* say what fails the build
- *(readme)* smooth clunky wording
- *(readme)* say how to install the agent skill
- *(readme)* document the gitignore key
- *(words)* drop prose and stray from the allowed list
- *(readme)* lower the reading grade to 7
- *(words)* prune words used at most twice
- *(words)* prune rare words of three or more syllables
- *(readme)* document init and the 12dicts list
- *(models)* rename findings to hits
- *(readme)* say jargonlint lints any text file
- *(properties)* add proptest and fold the random word test into it
- *(words)* split case by hand with no allocation, drop heck
- *(config)* read only exit and file rules before the user config
- *(text)* swap pulldown-cmark for regex, split words with heck
