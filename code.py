#!/usr/bin/env python3
import numpy as np
import scipy as sci
import matplotlib as plt

#created with help from gemini 4 neon (high thinking)

#######Parameters#######

#Physical constants
gravity = 9.81 #m/s^2
rho = 1.225 #kg/m^3 (air density at sea level)

#Bullet characteristics for .303 Birtish Ball
mass = 0.01128 #kg
diameter = 0.007925 #m
radius = diameter/2
area = np.pi * radius**2 #m^2 (cross sectional area)
muzzleVelocity = 743.7 #m/s (based on SMLE Mk III)
dragCoefficent = 0.30
magnusCoefficent = 0.50 #tunable parameter

#dynamical systems constants
drag = rho * dragCoefficent * area / (2.0*mass)
kMagnus = rho * area * radius

def spin_rate(v0, twist_in):
    """Angular spin rate omega (rad/s) from muzzle velocity and twist (in/turn)."""
    if twist_in is None or np.isinf(twist_in):
        return 0.0
    twist_m = twist_in * 0.0254
    return 2.0 * np.pi * v0 / twist_m



def derivatives(state, omega_vec, wind):
    """3D autonomous ODE system: state = [x, y, z, vx, vy, vz]."""
    vx, vy, vz = state[3], state[4], state[5]
    v = np.array([vx, vy, vz])
    v_rel = v - wind
    speed = np.linalg.norm(v_rel)

    a_grav = np.array([0.0, -G, 0.0])
    a_drag = -C_DRAG * speed * v_rel
    a_magnus = K_MAGNUS * np.cross(omega_vec, v_rel)

    a = a_grav + a_drag + a_magnus
    return np.array([vx, vy, vz, a[0], a[1], a[2]])

















