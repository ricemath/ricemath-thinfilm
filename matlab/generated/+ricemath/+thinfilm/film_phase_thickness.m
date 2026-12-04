function [out, err] = film_phase_thickness(varargin)
% FILM_PHASE_THICKNESS Thin-film C library binding.
% Usage: out = ricemath.thinfilm.film_phase_thickness(ambient, film, wavelength, angle).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film: layer; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('film_phase_thickness', {'1', 'layer', '1', '1'}, 'complex', varargin, nargout);
end
