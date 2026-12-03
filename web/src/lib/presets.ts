import ballsData from './assets/balls.json';
import environmentsData from './assets/environments.json';

export interface BallPreset {
  id: string;
  name: string;
  subtitle: string;
  radius: number;     // m
  mass: number;       // kg
  dragCoeff: number;  // C_D
}

export interface EnvironmentPreset {
  id: string;
  name: string;
  subtitle: string;
  gravity: number;    // m/s^2
  airDensity: number; // kg/m^3
}

export const BALL_PRESETS: BallPreset[] = ballsData;
export const ENVIRONMENT_PRESETS: EnvironmentPreset[] = environmentsData;
