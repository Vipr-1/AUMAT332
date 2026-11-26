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
magnusCoefficent

