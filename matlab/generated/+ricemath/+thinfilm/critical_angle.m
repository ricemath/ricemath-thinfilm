function [out, err] = critical_angle(varargin)
% CRITICAL_ANGLE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.critical_angle(incident, transmitted).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   incident: 1; polarization 0=S, 1=P; struct fields as in C.
%   transmitted: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('critical_angle', {'1', '1'}, 'real', varargin, nargout);
end
