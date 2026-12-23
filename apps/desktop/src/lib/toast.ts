import { toast } from "vue-sonner";

export const toastOptions = {
  classes: {
    toast: "rounded-xl! font-sans! shadow-lg! [&_[data-icon]]:text-current!",
    title: "text-[13px]! font-medium! leading-5!",
    description: "text-[13px]!",
    success: "bg-foreground! text-background! border-border!",
    error: "bg-destructive! text-destructive-foreground! border-destructive!",
    closeButton: "bg-background! text-foreground! border-border!",
  },
};

export function showToast(kind: "ok" | "error", message: string) {
  if (kind === "error") toast.error(message, { duration: 6000 });
  else toast.success(message, { duration: 4200 });
}
