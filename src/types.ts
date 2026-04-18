export interface Button {
  id: string;
  label: string;
  file_path: string;
  volume: number;
  hotkey: string | null;
}

export interface Page {
  id: string;
  name: string;
  buttons: Button[];
}

export interface Config {
  selected_input_device: string;
  selected_output_device: string;
  selected_monitor_device: string;
  mic_level: number;
  duck_factor: number;
  master_level: number;
  monitor_volume: number;
  pages: Page[];
}

export interface AudioDevice {
  name: string;
  is_default: boolean;
}
