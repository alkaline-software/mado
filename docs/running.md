# Running it

The dev build, the relaunch after a change, and the clean-up after a release.

```
cargo build -p mado-app && scripts/relaunch.sh   # quit the running Mado, start the new build as an app
scripts/dev-app.sh                               # start the build as target/debug/dev.noindex/Mado.app
```

The dev build runs as a bundle of its own (`com.alkalinesoftware.mado.dev`), signed with the developer's identity when the keychain has one, so the Accessibility given to it outlives a rebuild. The release (`com.alkalinesoftware.mado`) is a separate entry in Privacy & Security.

One dev build at a time. After a change to the app, build it and run `scripts/relaunch.sh` as the last command; a change to documents alone needs no relaunch. A release ends with nothing compiled left: `scripts/release-clean.sh` deletes `target/` and `dist/` and empties the virtual machines (`docs/release.md`).
