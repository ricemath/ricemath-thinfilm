function [out, err] = ideal_ar_index(varargin)
% IDEAL_AR_INDEX Thin-film C library binding.
% Usage: out = ricemath.thinfilm.ideal_ar_index(ambient, substrate).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   substrate: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('ideal_ar_index', {'1', '1'}, 'real', varargin, nargout, {'ambient', 'substrate'});
end
