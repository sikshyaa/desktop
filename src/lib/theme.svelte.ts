// Light ("paper") / dark ("blackboard") theme. Follows the computer's setting
// unless a teacher picks one in the teacher area. The choice is applied before
// first paint by a tiny script in app.html, using the same storage key.

export type ThemeChoice = "system" | "light" | "dark";

const KEY = "sikshyaa.theme";
const media = () => window.matchMedia("(prefers-color-scheme: dark)");

function read(): ThemeChoice {
  const v = localStorage.getItem(KEY);
  return v === "light" || v === "dark" ? v : "system";
}

function apply(choice: ThemeChoice) {
  const dark = choice === "dark" || (choice === "system" && media().matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

class Theme {
  choice = $state<ThemeChoice>("system");

  init() {
    this.choice = read();
    apply(this.choice);
    media().addEventListener("change", () => apply(this.choice));
  }

  set(choice: ThemeChoice) {
    this.choice = choice;
    if (choice === "system") localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, choice);
    apply(choice);
  }
}

export const theme = new Theme();
