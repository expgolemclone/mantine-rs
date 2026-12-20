{
  const theme = localStorage.getItem("mantine-ui-scheme") || "auto";
  const dark = theme === "dark" || (theme === "auto" && matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.mantineColorScheme = dark ? "dark" : "light";
  if (new URLSearchParams(location.search).has("embed")) document.documentElement.dataset.embed = "";
}
