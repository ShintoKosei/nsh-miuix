import { defineConfig } from "vitepress";
import locales from "./locales/index.ts";

export default defineConfig({
  base: "/",
  title: "nsh-miuix",
  cleanUrls: true,
  lastUpdated: true,
  ignoreDeadLinks: [/^\/demo(\/|$)/],
  locales: locales.locales,
  head: [
    [
      "script",
      {},
      `(function(){
        try {
          if (typeof window === 'undefined' || typeof localStorage === 'undefined') return;
          var KEY = 'nsh-miuix-locale-redirected';
          if (localStorage.getItem(KEY)) return;
          localStorage.setItem(KEY, '1');
          var lang = (navigator.language || '').toLowerCase();
          var isSimplifiedZh = lang === 'zh-cn' || lang === 'zh-sg' || lang.indexOf('zh-hans') === 0;
          if (!isSimplifiedZh) return;
          var path = window.location.pathname || '/';
          if (path.indexOf('/zh_CN') === 0 || path.indexOf('/demo') === 0) return;
          var target = '/zh_CN' + (path.charAt(0) === '/' ? path : '/' + path);
          window.location.replace(target + window.location.search + window.location.hash);
        } catch (e) {}
      })();`,
    ],
    ["meta", { name: "color-scheme", content: "light dark" }],
    ["meta", { name: "theme-color", content: "#3482ff" }],
    ["link", { rel: "icon", type: "image/png", href: "/logo.png" }],
    ["link", { rel: "preconnect", href: "https://cdn-font.hyperos.mi.com" }],
    [
      "link",
      {
        rel: "stylesheet",
        href: "https://cdn-font.hyperos.mi.com/font/css?family=MiSans_VF:VF:Chinese_Simplify,Latin&display=swap",
      },
    ],
  ],
  markdown: {
    image: {
      lazyLoading: true,
    },
  },
  themeConfig: {
    logo: "/logo.png",
    socialLinks: [{ icon: "github", link: "https://github.com/ShintoKosei/nsh-miuix" }],
    search: {
      provider: "local",
      options: {
        locales: {
          zh_CN: {
            translations: {
              button: {
                buttonText: "搜索文档",
                buttonAriaLabel: "搜索文档",
              },
              modal: {
                noResultsText: "无法找到相关结果",
                resetButtonTitle: "清除查询条件",
                footer: {
                  selectText: "选择",
                  navigateText: "切换",
                  closeText: "关闭",
                },
              },
            },
          },
        },
      },
    },
  },
});
