function [out, err] = film_transmission(varargin)
% FILM_TRANSMISSION Thin-film C library binding.
% Usage: out = ricemath.thinfilm.film_transmission(polarization, ambient, film, substrate, wavelength, angle).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   polarization: 1; polarization 0=S, 1=P; struct fields as in C.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film: layer; polarization 0=S, 1=P; struct fields as in C.
%   substrate: complex; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('film_transmission', {'1', '1', 'layer', 'complex', '1', '1'}, 'complex', varargin, nargout, {'polarization', 'ambient', 'film', 'substrate', 'wavelength', 'angle'});
end
