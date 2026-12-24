function [out, err] = bragg_reflectance(varargin)
% BRAGG_REFLECTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.bragg_reflectance(high, low, pairs, ambient, substrate).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   high: 1; polarization 0=S, 1=P; struct fields as in C.
%   low: 1; polarization 0=S, 1=P; struct fields as in C.
%   pairs: 1; polarization 0=S, 1=P; struct fields as in C.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   substrate: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('bragg_reflectance', {'1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'high', 'low', 'pairs', 'ambient', 'substrate'});
end
