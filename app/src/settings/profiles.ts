import { invoke } from "@tauri-apps/api/core";

export function setProfileColor<Browsers>(id: string, profile: string, color: string | null) {
  return invoke<Browsers>("browsers_set_profile_color", { id, profile, color });
}

export function makeProfileDefault<Browsers>(id: string, profile: string) {
  return invoke<Browsers>("browsers_make_profile_default", { id, profile });
}

export function showAll<Browsers>() {
  return invoke<Browsers>("browsers_show_all");
}

export function openProfileManager(id: string) {
  return invoke<boolean>("browsers_open_profile_manager", { id });
}

export function setGrouped<Settings>(grouped: boolean) {
  return invoke<Settings>("browsers_set_grouped", { grouped });
}
