# jargonlint plugin

With this plugin, an agent can use the `/jargonlint` skill. Run it in a repo.
It sets up the config and has you pick the rare words to drop. Then it writes
each hit in plain English at the grade you set.

The skill uses the `jargonlint` command, so install it first:

```sh
cargo install jargonlint
```

The plugin has the same version as the crate. See the
[main README](https://github.com/MitchellRhysHall/jargonlint) for the rest.
