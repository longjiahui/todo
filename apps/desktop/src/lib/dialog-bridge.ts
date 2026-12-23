import { ref } from "vue";

// The edit dialog lives in its own Vue app (vite-dialogs-plugin), so window close
// requests reach it through this tiny shared bridge instead of a template ref.
export const activeEditDialog = ref(false);
export const editCloseRequest = ref(0);

export function requestEditDialogClose() {
  editCloseRequest.value++;
}
