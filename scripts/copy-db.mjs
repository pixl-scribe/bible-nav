/* global console, process, URL */
/**
 * Bundles the modules the app ships with, from bible-nav-modules: each
 * module compressed and named with its version (<id>-<version>.db.gz) so the
 * app can see it's already installed without unpacking it, plus its signed
 * manifest (<id>-<version>.manifest.json and .manifest.sig), which the app
 * checks before opening the module. Each bundled module is pinned in
 * src-tauri/src/core/integrity/pins.rs.
 *
 * Every module is checked before anything is changed: its export must be the
 * file its manifest names, with the same size and SHA-256. A bundled .db.gz
 * that already unpacks to exactly that file is left as it is, so running this
 * again changes nothing (gzip's bytes differ between tools and systems, but
 * the module inside is what the app checks).
 *
 * Run from anywhere: `npm run copy-db`. Needs bible-nav-modules beside this
 * repository, with the modules generated (`npm start -- generate --id <id>`).
 */
import { createHash } from 'node:crypto';
import {
  copyFileSync,
  createReadStream,
  createWriteStream,
  existsSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
} from 'node:fs';
import { basename, join } from 'node:path';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';
import { createGunzip, createGzip } from 'node:zlib';

const BUNDLED = [
  'eng_kjv',
  'grc_scrivener',
  'eng_strongs_heb',
  'eng_strongs_grc',
];

const app = fileURLToPath(new URL('..', import.meta.url));
const modulesRepo = join(app, '..', 'bible-nav-modules');
const exportsDir = join(modulesRepo, 'exports');
const statementsDir = join(modulesRepo, 'keys', 'statements');
const resources = join(app, 'src-tauri', 'resources');
const builtInKeys = join(app, 'src-tauri', 'keys');
const target = join(app, 'src-tauri', 'target');

function fail(message) {
  console.error(`copy-db: ${message}`);
  process.exit(1);
}

/** The module's version, from the `version:` line of its config.yaml. */
function versionOf(id) {
  const config = join(modulesRepo, 'assets', id, 'config.yaml');
  if (!existsSync(config)) fail(`${config} not found`);
  const line = readFileSync(config, 'utf8')
    .split(/\r?\n/)
    .find((l) => /^version:/.test(l));
  const version = line?.replace(/^version:\s*/, '').trim();
  // Only a plain x.y.z version, since it becomes part of file names.
  if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
    fail(`no x.y.z version in ${config} (found ${JSON.stringify(version)})`);
  }
  return version;
}

/**
 * SHA-256 (hex) of what the streams give, one passing into the next. They're
 * joined by pipeline, which (unlike .pipe) passes on an error from any of them.
 */
async function sha256Of(...streams) {
  const hash = createHash('sha256');
  await pipeline(...streams, hash);
  return hash.digest('hex');
}

/** SHA-256 of what a .gz file unpacks to, or null if it isn't valid gzip. */
async function unpackedSha256(gz) {
  try {
    return await sha256Of(createReadStream(gz), createGunzip());
  } catch {
    return null;
  }
}

/** Copies a file unless the destination already holds the same bytes. */
function copyIfChanged(from, to) {
  if (existsSync(to) && readFileSync(to).equals(readFileSync(from)))
    return false;
  copyFileSync(from, to);
  return true;
}

// 1. Check every module before changing anything, so a missing or
// mismatched export leaves the bundled modules as they were.
const modules = [];
for (const id of BUNDLED) {
  const version = versionOf(id);
  const name = `${id}-${version}`;
  const db = join(exportsDir, `${name}.db`);
  const manifest = join(exportsDir, `${name}.manifest.json`);
  const sig = join(exportsDir, `${name}.manifest.sig`);
  for (const file of [db, manifest, sig]) {
    if (!existsSync(file))
      fail(`${file} not found; generate ${id} in bible-nav-modules first`);
  }
  const m = JSON.parse(readFileSync(manifest, 'utf8'));
  const sha256 = await sha256Of(createReadStream(db));
  const problems = [
    m.module?.id !== id && `its manifest is for ${m.module?.id}`,
    m.module?.version !== version &&
      `its manifest is for version ${m.module?.version}`,
    m.file?.name !== `${name}.db` && `its manifest names ${m.file?.name}`,
    m.file?.size !== statSync(db).size &&
      `its size differs from the manifest's`,
    m.file?.sha256 !== sha256 && `its SHA-256 differs from the manifest's`,
  ].filter(Boolean);
  if (problems.length > 0) fail(`${name}.db: ${problems.join('; ')}`);
  modules.push({ id, name, db, manifest, sig, sha256 });
}

// 2. Bundle each module, and remove its older versions. First remove any
// temporary file left by a run that was stopped (Ctrl+C) while writing.
for (const file of readdirSync(resources)) {
  if (file.endsWith('.db.gz.tmp')) {
    rmSync(join(resources, file));
    console.log(`Removed ${file}, left by an earlier run`);
  }
}
const current = new Set();
for (const { id, name, db, manifest, sig, sha256 } of modules) {
  const gz = join(resources, `${name}.db.gz`);
  if (existsSync(gz) && (await unpackedSha256(gz)) === sha256) {
    console.log(`${name} is already bundled`);
  } else {
    // Write beside it, then rename, so a failed run never leaves half a file.
    // The temporary file is removed on any failure: Tauri bundles everything
    // in resources/.
    const temp = `${gz}.tmp`;
    try {
      await pipeline(
        createReadStream(db),
        createGzip({ level: 9 }),
        createWriteStream(temp)
      );
      if ((await unpackedSha256(temp)) !== sha256) {
        throw new Error(`${temp} doesn't unpack to ${name}.db`);
      }
      renameSync(temp, gz);
    } catch (error) {
      rmSync(temp, { force: true });
      fail(error.message);
    }
    console.log(`Bundled ${name}`);
  }
  copyIfChanged(manifest, join(resources, `${name}.manifest.json`));
  copyIfChanged(sig, join(resources, `${name}.manifest.sig`));
  current
    .add(`${name}.db.gz`)
    .add(`${name}.manifest.json`)
    .add(`${name}.manifest.sig`);

  // Other versions of this module (and the old unversioned <id>.db.gz).
  const old = new RegExp(
    `^${id}(\\.db\\.gz|-\\d+\\.\\d+\\.\\d+\\.(db\\.gz|manifest\\.json|manifest\\.sig))$`
  );
  for (const file of readdirSync(resources)) {
    if (old.test(file) && !current.has(file)) {
      rmSync(join(resources, file));
      console.log(`Removed ${file}`);
    }
  }
}

// 3. Key statements published in bible-nav-modules are built into the app
// (src-tauri/keys, listed in BUILT_IN_STATEMENTS in keys.rs).
if (existsSync(statementsDir)) {
  for (const file of readdirSync(statementsDir).sort()) {
    if (!/^bible-nav-keys-.*\.json$/.test(file)) continue;
    const statement = join(statementsDir, file);
    const sig = statement.replace(/\.json$/, '.sig');
    if (!existsSync(sig)) fail(`${sig} not found; sign the statement first`);
    copyFileSync(statement, join(builtInKeys, file));
    copyFileSync(sig, join(builtInKeys, basename(sig)));
    console.log(
      `Copied key statement ${file}; list it in BUILT_IN_STATEMENTS in keys.rs`
    );
  }
}

// 4. Cargo copies resources into target/<profile>/resources but never removes
// ones deleted here, and the app would try to install a stale bundled module
// at startup. Remove bundled-module files there that are no longer in
// resources.
if (existsSync(target)) {
  for (const profile of readdirSync(target)) {
    const built = join(target, profile, 'resources');
    if (!existsSync(built)) continue;
    for (const file of readdirSync(built)) {
      const ours = BUNDLED.some((id) => file.startsWith(id));
      if (ours && !existsSync(join(resources, file))) {
        rmSync(join(built, file), { force: true });
        console.log(`Removed stale build copy ${join(built, file)}`);
      }
    }
  }
}
