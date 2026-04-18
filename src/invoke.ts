import { invoke } from "@tauri-apps/api/core";
import type { Config, AudioDevice, Button } from "./types";

export const api = {
  getConfig: () => invoke<Config>("get_config"),
  getInputDevices: () => invoke<AudioDevice[]>("get_input_devices"),
  getOutputDevices: () => invoke<AudioDevice[]>("get_output_devices"),
  setInputDevice: (name: string) => invoke<void>("set_input_device", { name }),
  setOutputDevice: (name: string) =>
    invoke<void>("set_output_device", { name }),
  setMicLevel: (level: number) => invoke<void>("set_mic_level", { level }),
  setDuckFactor: (factor: number) =>
    invoke<void>("set_duck_factor", { factor }),
  setMasterLevel: (level: number) =>
    invoke<void>("set_master_level", { level }),
  setMonitorVolume: (level: number) =>
    invoke<void>("set_monitor_volume", { level }),
  setMonitorDevice: (name: string) =>
    invoke<void>("set_monitor_device", { name }),
  triggerSound: (filePath: string, volume: number) =>
    invoke<void>("trigger_sound", { filePath, volume }),
  setMicMuted: (muted: boolean) => invoke<void>("set_mic_muted", { muted }),
  addPage: (name: string) => invoke<void>("add_page", { name }),
  renamePage: (pageId: string, name: string) =>
    invoke<void>("rename_page", { pageId, name }),
  deletePage: (pageId: string) => invoke<void>("delete_page", { pageId }),
  addButton: (pageId: string, label: string, filePath: string) =>
    invoke<void>("add_button", { pageId, label, filePath }),
  updateButton: (pageId: string, button: Button) =>
    invoke<void>("update_button", { pageId, button }),
  deleteButton: (pageId: string, buttonId: string) =>
    invoke<void>("delete_button", { pageId, buttonId }),
  checkVirtualDevice: () => invoke<boolean>("check_virtual_device"),
  setupLinuxDevice: () => invoke<void>("setup_linux_device"),
  registerHotkey: (hotkey: string, filePath: string, volume: number) =>
    invoke<void>("register_hotkey", { hotkey, filePath, volume }),
  unregisterHotkey: (hotkey: string) =>
    invoke<void>("unregister_hotkey", { hotkey }),
};
