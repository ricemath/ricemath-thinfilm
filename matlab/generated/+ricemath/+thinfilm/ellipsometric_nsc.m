function [out, err] = ellipsometric_nsc(varargin)
% ELLIPSOMETRIC_NSC Thin-film C library binding.
% Usage: out = ricemath.thinfilm.ellipsometric_nsc(psi, delta).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   psi: 1; polarization 0=S, 1=P; struct fields as in C.
%   delta: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: one output throws; [out, err] returns [] and C error details.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('ellipsometric_nsc', {'1', '1'}, 'real', varargin, nargout);
end
