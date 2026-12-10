import { defineConfig } from "vitepress";
import en_US from "./en_US.ts";
import zh_CN from "./zh_CN.ts";

export default defineConfig({
  locales: {
    root: {
      label: "English",
      lang: en_US.lang,
      description: en_US.description,
      themeConfig: en_US.themeConfig,
    },
    zh_CN: {
      label: "简体中文",
      lang: zh_CN.lang,
      link: "/zh_CN/",
      description: zh_CN.description,
      themeConfig: zh_CN.themeConfig,
    },
  },
});
