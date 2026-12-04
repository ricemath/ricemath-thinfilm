function [out, err] = normal_index(varargin)
% NORMAL_INDEX Thin-film C library binding.
% Usage: out = ricemath.thinfilm.normal_index(index, tangential_index).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   index: complex; polarization 0=S, 1=P; struct fields as in C.
%   tangential_index: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('normal_index', {'complex', '1'}, 'complex', varargin, nargout);
end
