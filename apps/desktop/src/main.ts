import { createApp } from "vue";
import "@fontsource-variable/outfit";
import "@fontsource-variable/geist-mono";
import "vue-sonner/style.css";
import "./style.css";
import App from "./App.vue";
import { initTheme } from "./composables/useTheme";

initTheme();
createApp(App).mount("#app");
