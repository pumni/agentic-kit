import { access } from "node:fs/promises";

await access(new URL("../src/form.mjs", import.meta.url));
