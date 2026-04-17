import { invoke } from '@tauri-apps/api/core';
import type { Config, AudioDevice, Button } from './types';

export const api = {
  getConfig: () => invoke<Config>('get_config'),
  getInputDevices: () => invoke<AudioDevice[]>('get_input_devices'),
  getOutputDevices: () => invoke<AudioDevice[]>('get_output_devices'),
  setInputDevice: (name: string) => invoke<void>('set_input_device', { name }),
  setOutputDevice: (name: string) => invoke<void>('set_output_device', { name }),
  setMicLevel: (level: number) => invoke<void>('set_mic_level', { level }),
  setDuckFactor: (factor: number) => invoke<void>('set_duck_factor', { factor }),
  setMasterLevel: (level: number) => invoke<void>('set_master_level', { level }),
  triggerSound: (filePath: string, volume: number) =>
    invoke<void>('trigger_sound', { file_path: filePath, volume }),
  setMicMuted: (muted: boolean) => invoke<void>('set_mic_muted', { muted }),
  addPage: (name: string) => invoke<void>('add_page', { name }),
  renamePage: (pageId: string, name: string) =>
    invoke<void>('rename_page', { page_id: pageId, name }),
  deletePage: (pageId: string) => invoke<void>('delete_page', { page_id: pageId }),
  addButton: (pageId: string, label: string, filePath: string) =>
    invoke<void>('add_button', { page_id: pageId, label, file_path: filePath }),
  updateButton: (pageId: string, button: Button) =>
    invoke<void>('update_button', { page_id: pageId, button }),
  deleteButton: (pageId: string, buttonId: string) =>
    invoke<void>('delete_button', { page_id: pageId, button_id: buttonId }),
  checkVirtualDevice: () => invoke<boolean>('check_virtual_device'),
  setupLinuxDevice: () => invoke<void>('setup_linux_device'),
  registerHotkey: (hotkey: string, filePath: string, volume: number) =>
    invoke<void>('register_hotkey', { hotkey, file_path: filePath, volume }),
  unregisterHotkey: (hotkey: string) => invoke<void>('unregister_hotkey', { hotkey }),
};
