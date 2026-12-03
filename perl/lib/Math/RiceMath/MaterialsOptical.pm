package Math::RiceMath::MaterialsOptical;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::MaterialsOptical - optical materials functions over the C library

=head1 SYNOPSIS

    use Math::RiceMath::MaterialsOptical;
    print $Math::RiceMath::MaterialsOptical::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-materials-optical crate with
L<FFI::Platypus>. Later releases of this dist add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
