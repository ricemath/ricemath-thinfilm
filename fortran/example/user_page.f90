program user_page
  use ricemath_thinfilm
  implicit none
  real(8) :: reflected, angle
  integer :: status
  type(rm_error_detail) :: detail

  status = thinfilm_interface_reflectance(RM_POLARIZATION_S, (1.0d0, 0.0d0), &
      (1.5d0, 0.0d0), 0.0d0, reflected)
  if (status == RM_OK) print '(a,f8.6)', 'Reflectance: ', reflected

  status = thinfilm_brewster_angle(-1.0d0, 1.5d0, angle, detail)
  if (status /= RM_OK) then
    print '(a,i0)', 'Status: ', status
    print '(a,i0)', 'Kind: ', thinfilm_error_kind(status)
    print '(a,i0)', 'Argument: ', int(iand(ishft(detail%code, -8), 255)) - 1
    print '(a)', 'Reason: '//thinfilm_detail_text(detail)
  end if
end program user_page
