function [out, err] = film_transmittance(varargin)
% FILM_TRANSMITTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.film_transmittance(polarization, ambient, film, substrate, wavelength, angle).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   polarization: 1; polarization 0=S, 1=P; struct fields as in C.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film: layer; polarization 0=S, 1=P; struct fields as in C.
%   substrate: complex; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('film_transmittance', {'1', '1', 'layer', 'complex', '1', '1'}, 'real', varargin, nargout);
end
