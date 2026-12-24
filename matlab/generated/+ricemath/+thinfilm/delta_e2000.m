function [out, err] = delta_e2000(varargin)
% DELTA_E2000 Thin-film C library binding.
% Usage: out = ricemath.thinfilm.delta_e2000(lab1, lab2).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   lab1: 3; polarization 0=S, 1=P; struct fields as in C.
%   lab2: 3; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('delta_e2000', {'3', '3'}, 'real', varargin, nargout, {'lab1', 'lab2'});
end
