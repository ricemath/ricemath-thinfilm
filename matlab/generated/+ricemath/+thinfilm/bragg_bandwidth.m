function [out, err] = bragg_bandwidth(varargin)
% BRAGG_BANDWIDTH Thin-film C library binding.
% Usage: out = ricemath.thinfilm.bragg_bandwidth(high, low).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   high: 1; polarization 0=S, 1=P; struct fields as in C.
%   low: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('bragg_bandwidth', {'1', '1'}, 'real', varargin, nargout, {'high', 'low'});
end
