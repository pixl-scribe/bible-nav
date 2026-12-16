#!/bin/zsh
# Bundles the modules the app ships with, from bible-nav-modules: each
# module compressed and named with its version (<id>-<version>.db.gz) so the
# app can see it's already installed without unpacking it, plus its signed
# manifest (<id>-<version>.manifest.json and .manifest.sig), which the app
# checks before opening the module. Each bundled module is pinned in
# src-tauri/src/modules/pins.rs.
set -e
setopt null_glob  # Globs with no matches expand to nothing, for rm.
exports=../bible-nav-modules/exports
resources=./src-tauri/resources
bundled=(eng_kjv grc_scrivener eng_strongs_heb eng_strongs_grc)
for id in $bundled; do
  version=$(sed -n 's/^version: *//p' ../bible-nav-modules/assets/$id/config.yaml)
  rm -f $resources/$id.db.gz $resources/$id-*.db.gz $resources/$id-*.manifest.json $resources/$id-*.manifest.sig
  gzip -n -c "$exports/$id-${version}.db" > "$resources/$id-${version}.db.gz"
  cp "$exports/$id-${version}.manifest.json" "$exports/$id-${version}.manifest.sig" $resources/
  print "Bundled $id-${version}"
done

# Key statements published in bible-nav-modules are built into the app
# (src-tauri/keys, listed in BUILT_IN_STATEMENTS in keys.rs).
statements=../bible-nav-modules/keys/statements
for statement in $statements/bible-nav-keys-*.json; do
  cp "$statement" "${statement:r}.sig" ./src-tauri/keys/
  print "Copied key statement ${statement:t}; list it in BUILT_IN_STATEMENTS in keys.rs"
done

# Cargo copies resources into target/<profile>/resources but never removes
# ones deleted here, and the app would try to install a stale bundled module
# at startup. Remove bundled-module files there that are no longer in
# resources.
for id in $bundled; do
  for built in ./src-tauri/target/*/resources/$id*; do
    if [[ ! -e "$resources/${built:t}" ]]; then
      rm -f "$built"
      print "Removed stale build copy $built"
    fi
  done
done
