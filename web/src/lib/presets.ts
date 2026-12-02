import ballsData from './assets/balls.json';
import environmentsData from './assets/environments.json';
import spinsData from './assets/spins.json';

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

export interface SpinPreset {
  id: string;
  name: string;
  subtitle: string;
  targetBeta: number; // s^-1
  speed0: number;     // m/s
  angleDeg: number;   // deg
}

export const BALL_PRESETS: BallPreset[] = ballsData;
export const ENVIRONMENT_PRESETS: EnvironmentPreset[] = environmentsData;
export const SPIN_PRESETS: SpinPreset[] = spinsData;
