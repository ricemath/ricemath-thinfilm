function [out, err] = film_extremum_wavelength(varargin)
% FILM_EXTREMUM_WAVELENGTH Thin-film C library binding.
% Usage: out = ricemath.thinfilm.film_extremum_wavelength(ambient, film_index, thickness, angle, order).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film_index: 1; polarization 0=S, 1=P; struct fields as in C.
%   thickness: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
%   order: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('film_extremum_wavelength', {'1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'ambient', 'film_index', 'thickness', 'angle', 'order'});
end
