function [out, err] = film_thickness_from_fringes(varargin)
% FILM_THICKNESS_FROM_FRINGES Thin-film C library binding.
% Usage: out = ricemath.thinfilm.film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, wavelength_2).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film_index: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength_1: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength_2: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('film_thickness_from_fringes', {'1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'ambient', 'film_index', 'angle', 'wavelength_1', 'wavelength_2'});
end
