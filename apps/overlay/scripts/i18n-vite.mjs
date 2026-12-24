// Plugin Vite: bọc chữ có trong từ điển Anh; JSON nội dung dịch lúc nạp.
import { readFileSync } from "node:fs";
import { isSource, JSON_FILES, readDict, transform } from "./i18n-core.mjs";

const ID = "\0i18n-json:";

export default function i18n() {
  let dict;
  return {
    name: "vpoe2-i18n",
    enforce: "pre",
    buildStart() { dict = readDict("ui"); },
    async resolveId(source, importer) {
      if (!source.endsWith(".json")) return null;
      const r = await this.resolve(source, importer, { skipSelf: true });
      const at = JSON_FILES.indexOf(r?.id.replace(/\\/g, "/"));
      return at < 0 ? null : `${ID}${at}`;
    },
    load(id) {
      if (!id.startsWith(ID)) return null;
      const file = JSON_FILES[Number(id.slice(ID.length))];
      this.addWatchFile(file);
      return `import { trDeep } from "/src/i18n.ts";\nexport default trDeep(${JSON.stringify(JSON.parse(readFileSync(file, "utf8")))});`;
    },
    transform(code, id) {
      const file = id.replace(/\\/g, "/");
      if (file.includes("?") || !file.includes("/src/") || !isSource(file)) return null;
      const out = transform(code, file, (k) => Object.hasOwn(dict, k));
      return out == null ? null : { code: out, map: null };
    },
  };
}
