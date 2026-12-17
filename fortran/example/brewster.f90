program brewster
  use ricemath_thinfilm
  implicit none
  real(8) :: angle
  integer :: status
  character(len=32) :: text

  status = thinfilm_brewster_angle(1.0d0, 1.5d0, angle)
  if (status /= RM_OK) then
    print '(a,i0)', 'error, status ', status
    stop 1
  end if
  write (text, '(f12.10)') angle
  print '(a)', 'Brewster angle: '//trim(adjustl(text))//' rad'
end program brewster
