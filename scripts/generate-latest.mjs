import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [tag, repository, notesFile, directory] = process.argv.slice(2);
if (!/^v\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(tag) ||
    !/^[\w.-]+\/[\w.-]+$/.test(repository) || !notesFile || !directory) {
  throw new Error("Usage: node scripts/generate-latest.mjs v1.0.0 owner/repo notes.md release");
}

function asset(name) {
  const signature = readFileSync(join(directory, name + ".sig"), "utf8").trim();
  if (!signature) throw new Error("Empty signature for " + name);
  return { signature, url: `https://github.com/${repository}/releases/download/${tag}/${name}` };
}

const mac = asset("FitSize-macos-universal.app.tar.gz");
const manifest = {
  version: tag.slice(1),
  notes: readFileSync(notesFile, "utf8").trim(),
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": asset("FitSize-windows-x64-setup.exe"),
    "windows-aarch64": asset("FitSize-windows-arm64-setup.exe"),
    "darwin-x86_64": mac,
    "darwin-aarch64": mac,
  },
};
writeFileSync(join(directory, "latest.json"), JSON.stringify(manifest, null, 2) + "\n");
