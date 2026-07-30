export function validationMessage(value) {
  return value.trim() === "" ? "Name is required" : "";
}
