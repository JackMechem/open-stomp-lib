import DefaultTheme from "vitepress/theme";
import type { Theme } from "vitepress";
import Reamp from "./Reamp.vue";
import "./custom.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("Reamp", Reamp);
  },
} satisfies Theme;
