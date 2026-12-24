function [out, err] = penetration_depth(varargin)
% PENETRATION_DEPTH Thin-film C library binding.
% Usage: out = ricemath.thinfilm.penetration_depth(incident, transmitted, angle, wavelength).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   incident: 1; polarization 0=S, 1=P; struct fields as in C.
%   transmitted: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('penetration_depth', {'1', '1', '1', '1'}, 'real', varargin, nargout, {'incident', 'transmitted', 'angle', 'wavelength'});
end
