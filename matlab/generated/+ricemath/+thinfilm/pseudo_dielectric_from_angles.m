function [out, err] = pseudo_dielectric_from_angles(varargin)
% PSEUDO_DIELECTRIC_FROM_ANGLES Thin-film C library binding.
% Usage: out = ricemath.thinfilm.pseudo_dielectric_from_angles(psi, delta, ambient, angle).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   psi: 1; polarization 0=S, 1=P; struct fields as in C.
%   delta: 1; polarization 0=S, 1=P; struct fields as in C.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('pseudo_dielectric_from_angles', {'1', '1', '1', '1'}, 'complex', varargin, nargout);
end
