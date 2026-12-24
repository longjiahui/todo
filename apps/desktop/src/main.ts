import { createApp } from "vue";
import { autoAnimatePlugin } from "@formkit/auto-animate/vue";
import "@fontsource-variable/outfit";
import "@fontsource-variable/geist-mono";
import "vue-sonner/style.css";
import "./style.css";
import App from "./App.vue";
import { initTheme } from "./composables/useTheme";

initTheme();
createApp(App).use(autoAnimatePlugin).mount("#app");
