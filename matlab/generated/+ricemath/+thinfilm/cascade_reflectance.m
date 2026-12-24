function [out, err] = cascade_reflectance(varargin)
% CASCADE_REFLECTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   front_reflectance: 1; polarization 0=S, 1=P; struct fields as in C.
%   front_transmittance: 1; polarization 0=S, 1=P; struct fields as in C.
%   front_reflectance_back: 1; polarization 0=S, 1=P; struct fields as in C.
%   front_transmittance_back: 1; polarization 0=S, 1=P; struct fields as in C.
%   back_reflectance: 1; polarization 0=S, 1=P; struct fields as in C.
%   internal: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('cascade_reflectance', {'1', '1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'front_reflectance', 'front_transmittance', 'front_reflectance_back', 'front_transmittance_back', 'back_reflectance', 'internal'});
end
