function [out, err] = cascade_transmittance(varargin)
% CASCADE_TRANSMITTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   front_transmittance: 1; polarization 0=S, 1=P; struct fields as in C.
%   front_reflectance_back: 1; polarization 0=S, 1=P; struct fields as in C.
%   back_reflectance: 1; polarization 0=S, 1=P; struct fields as in C.
%   back_transmittance: 1; polarization 0=S, 1=P; struct fields as in C.
%   internal: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('cascade_transmittance', {'1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'front_transmittance', 'front_reflectance_back', 'back_reflectance', 'back_transmittance', 'internal'});
end
