export function applicable(definition, values, field) {
  if (definition.kind !== "admin-component") return true;
  const override = values.mode !== "register";
  if (["target", "method"].includes(field)) return override;
  if (["methodGroup", "parameters"].includes(field)) return override && Boolean(values.method?.trim());
  return true;
}

export function defaults(definition) {
  return Object.fromEntries((definition.options ?? []).map(field => [field.name, field.default ?? (
    field.type === "boolean" ? definition.kind === "admin-component" && ["generateTwig", "generateScss"].includes(field.name)
      : field.choices?.[0] ?? ""
  )]));
}

export function submittedOptions(definition, values) {
  return Object.fromEntries((definition.options ?? []).filter(field => applicable(definition, values, field.name))
    .filter(field => field.type === "boolean" || String(values[field.name] ?? "").trim() !== "")
    .map(field => [field.name, field.type === "integer" ? Number(values[field.name]) : values[field.name]]));
}

if (typeof document !== "undefined") {
  const element = id => document.getElementById(id);
  const form = element("scaffold");
  const template = element("template");
  const controls = new Map();
  let state;
  let selected;
  let busy = true;
  let editableName = "";
  let wasOverride = false;
  const draft = new Map();
  const api = window.openidea;
  const send = message => api.postMessage(JSON.stringify(message));
  const values = () => Object.fromEntries([...controls].map(([key, control]) => [key, control.type === "checkbox" ? control.checked : control.value]));

  function error(message = "") {
    element("error").textContent = message;
    element("error").hidden = !message;
  }

  function setBusy(value, message = "") {
    busy = value;
    form.setAttribute("aria-busy", String(value));
    for (const control of [template, element("directory"), element("browse"), element("create")]) control.disabled = value || !selected;
    element("create").textContent = value && selected ? "Creating…" : "Create";
    element("progress").textContent = message;
    updateApplicability();
  }

  function updateApplicability() {
    if (!selected) return;
    const current = values();
    const overriding = selected.kind === "admin-component" && current.mode === "override";
    if (overriding && !wasOverride) editableName = element("name").value;
    if (overriding) element("name").value = current.target ?? "";
    else if (wasOverride) element("name").value = editableName;
    wasOverride = overriding;
    element("name").disabled = busy || overriding;
    for (const field of selected.options ?? []) {
      const control = controls.get(field.name);
      control.disabled = busy || !applicable(selected, current, field.name);
      control.required = !control.disabled && (field.required || (selected.kind === "admin-component" && field.name === "target"));
    }
  }

  function remember() {
    if (selected) draft.set(selected.key, { name: wasOverride ? editableName : element("name").value, values: values() });
  }

  function choose(key) {
    remember();
    selected = state.scaffolds.find(scaffold => scaffold.key === key);
    controls.clear();
    element("options").replaceChildren();
    error();
    if (!selected) {
      element("fields").hidden = true;
      element("description").textContent = "No file generators are available in this category. Update Shopware LSP or choose another template.";
      setBusy(false);
      return;
    }
    template.value = selected.key;
    element("title").textContent = `Create ${selected.label}`;
    element("description").textContent = selected.description;
    element("fields").hidden = false;
    element("name").value = draft.get(key)?.name ?? "";
    element("name").placeholder = selected.namePlaceholder ?? "";
    wasOverride = false;
    const initial = draft.get(key)?.values ?? defaults(selected);
    for (const field of selected.options ?? []) {
      const row = document.createElement("div");
      row.className = "field";
      const label = document.createElement("label");
      label.htmlFor = `option-${field.name}`;
      let control;
      if (field.type === "boolean") {
        row.classList.add("checkbox-field");
        row.append(document.createElement("span"));
        control = document.createElement("input");
        control.type = "checkbox";
        control.checked = initial[field.name] === true;
        label.className = "checkbox";
        label.append(control, document.createTextNode(field.label));
        row.append(label);
      } else {
        label.textContent = `${field.label}${field.required ? " *" : ""}:`;
        if (field.choices?.length) {
          control = document.createElement("select");
          for (const choice of field.choices) {
            const option = document.createElement("option");
            option.value = choice;
            option.textContent = choice.charAt(0).toUpperCase() + choice.slice(1);
            control.append(option);
          }
        } else {
          control = document.createElement("input");
          control.type = field.type === "integer" ? "number" : "text";
          if (field.type === "integer") control.step = "1";
          control.autocomplete = "off";
          control.spellcheck = false;
        }
        control.value = initial[field.name];
        row.append(label, control);
      }
      control.id = `option-${field.name}`;
      control.addEventListener("input", updateApplicability);
      control.addEventListener("change", updateApplicability);
      controls.set(field.name, control);
      element("options").append(row);
    }
    setBusy(false);
    requestAnimationFrame(() => (element("name").disabled ? controls.get("target") : element("name"))?.focus());
  }

  template.addEventListener("change", () => choose(template.value));
  element("cancel").addEventListener("click", () => api.dialog.close());
  element("browse").addEventListener("click", () => {
    if (busy) return;
    setBusy(true, "Choose a target directory…");
    send({ op: "browse", session: state.session, directory: element("directory").value });
  });
  form.addEventListener("submit", event => {
    event.preventDefault();
    if (busy || !selected || !form.reportValidity()) return;
    error();
    const options = submittedOptions(selected, values());
    const message = { op: "submit", session: state.session, family: selected.family, kind: selected.kind,
      directory: element("directory").value, name: element("name").value, options };
    setBusy(true, "Preparing changes for review…");
    send(message);
  });
  api.onMessage(text => {
    let message;
    try { message = JSON.parse(text); } catch { return; }
    if (message.op === "init") {
      state = message;
      selected = null;
      draft.clear();
      element("directory").value = message.directory;
      template.replaceChildren();
      for (const category of message.categories) {
        const group = document.createElement("optgroup");
        group.label = category;
        for (const scaffold of message.scaffolds.filter(scaffold => scaffold.category === category)) {
          const option = document.createElement("option");
          option.value = scaffold.key;
          option.textContent = scaffold.label;
          group.append(option);
        }
        if (group.children.length) template.append(group);
      }
      const first = message.scaffolds.find(scaffold => scaffold.key === message.selected)
        ?? message.scaffolds.find(scaffold => scaffold.category === message.category)
        ?? message.scaffolds.find(scaffold => scaffold.category === message.categories[0]) ?? message.scaffolds[0];
      choose(first?.key);
    } else if (message.op === "error") {
      setBusy(false);
      error(message.message);
      element("error").focus();
    } else if (message.op === "prepared") api.dialog.close();
    else if (message.op === "directory") {
      element("directory").value = message.directory;
      setBusy(false);
    } else if (message.op === "idle") setBusy(false);
  });
  if (api.onThemeChange) api.onThemeChange(theme => { document.documentElement.dataset.theme = theme.dark ? "dark" : "light"; });
  send({ op: "ready" });
}
