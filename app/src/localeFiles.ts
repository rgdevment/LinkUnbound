/// The files every language folder must carry, checked against English's: `meta.json` and each
/// `app/<group>.json`. `files` maps a language code to its files, relative to its folder
/// (`meta.json`, `app/settings.json`). Returns one message per problem; none means all is well.
export function fileProblems(
  files: Readonly<Record<string, readonly string[]>>,
  reference = "en",
): string[] {
  const wanted = files[reference] ?? [];
  const problems: string[] = [];
  if (!files[reference])
    problems.push(`Missing locales/${reference}/: it is the reference language`);
  for (const [code, own] of Object.entries(files)) {
    if (code === reference) continue;
    for (const file of wanted.filter((name) => !own.includes(name))) {
      const folder = file.includes("/") ? `${file.slice(0, file.lastIndexOf("/") + 1)}` : "";
      problems.push(`Missing locales/${code}/${file}: copy it from locales/${reference}/${folder}`);
    }
    for (const file of own.filter((name) => !wanted.includes(name))) {
      problems.push(
        `Unexpected locales/${code}/${file}: locales/${reference}/ has no such file, delete or rename it`,
      );
    }
  }
  return problems;
}
