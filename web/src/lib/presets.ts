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

export const BALL_PRESETS: BallPreset[] = [
  {
    id: 'soccer',
    name: 'Soccer Ball',
    subtitle: 'Paper default · FIFA Size 5',
    radius: 0.11,
    mass: 0.43,
    dragCoeff: 0.25
  },
  {
    id: 'tennis',
    name: 'Tennis Ball',
    subtitle: 'Fuzzy felt · High drag',
    radius: 0.0335,
    mass: 0.058,
    dragCoeff: 0.55
  },
  {
    id: 'baseball',
    name: 'Baseball',
    subtitle: 'Dense & compact',
    radius: 0.0368,
    mass: 0.145,
    dragCoeff: 0.35
  },
  {
    id: 'basketball',
    name: 'Basketball',
    subtitle: 'Large radius · Men’s Size 7',
    radius: 0.12,
    mass: 0.624,
    dragCoeff: 0.50
  },
  {
    id: 'golf',
    name: 'Golf Ball',
    subtitle: 'Dimpled · Low drag',
    radius: 0.0213,
    mass: 0.0459,
    dragCoeff: 0.24
  },
  {
    id: 'pingpong',
    name: 'Ping Pong Ball',
    subtitle: 'Ultra-light · Extreme Magnus curl',
    radius: 0.02,
    mass: 0.0027,
    dragCoeff: 0.45
  }
];

export const ENVIRONMENT_PRESETS: EnvironmentPreset[] = [
  {
    id: 'earth',
    name: 'Earth (Sea Level)',
    subtitle: 'Paper default · Standard atmosphere',
    gravity: 9.81,
    airDensity: 1.225
  },
  {
    id: 'denver',
    name: 'Earth (High Altitude)',
    subtitle: 'Thin air · ~20% less drag & lift',
    gravity: 9.80,
    airDensity: 0.96
  },
  {
    id: 'moon',
    name: 'The Moon',
    subtitle: 'Low gravity · Pure vacuum parabola',
    gravity: 1.62,
    airDensity: 0.0
  },
  {
    id: 'mars',
    name: 'Mars',
    subtitle: '38% gravity · Very thin CO₂ air',
    gravity: 3.72,
    airDensity: 0.02
  },
  {
    id: 'venus',
    name: 'Venus',
    subtitle: 'Thick supercritical CO₂ · Extreme drag',
    gravity: 8.87,
    airDensity: 65.0
  },
  {
    id: 'titan',
    name: 'Titan (Saturn Moon)',
    subtitle: 'Low gravity + dense N₂ atmosphere',
    gravity: 1.35,
    airDensity: 5.3
  }
];


export const SPIN_PRESETS: SpinPreset[] = [
  {
    id: 'no-spin',
    name: 'No Spin',
    subtitle: 'Paper Table 1 · Pure drag node',
    targetBeta: 0.0,
    speed0: 26.0,
    angleDeg: 25.0
  },
  {
    id: 'mod-backspin',
    name: 'Moderate Backspin',
    subtitle: 'Paper Table 1 · ~6.7 rev/s (soccer)',
    targetBeta: 0.25,
    speed0: 26.0,
    angleDeg: 25.0
  },
  {
    id: 'strong-backspin',
    name: 'Strong Backspin',
    subtitle: 'Paper Table 1 · ~12.0 rev/s (soccer)',
    targetBeta: 0.45,
    speed0: 26.0,
    angleDeg: 25.0
  },
  {
    id: 'mod-topspin',
    name: 'Moderate Topspin',
    subtitle: 'Paper Table 1 · Downward dip',
    targetBeta: -0.25,
    speed0: 26.0,
    angleDeg: 25.0
  },
  {
    id: 'spiral-fig3',
    name: 'High Spiral Backspin',
    subtitle: 'Paper Figure 3 · Pronounced inward swirl',
    targetBeta: 0.65,
    speed0: 26.0,
    angleDeg: 25.0
  }
];
