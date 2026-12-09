package Math::RiceMath::MaterialsOptical::FFI;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use Exporter 'import';
use Math::RiceMath::MaterialsOptical::Error;
use FFI::Platypus;
use FFI::Platypus::Record ();
our $VERSION   = '0.1.1';
our @EXPORT_OK = qw(ffi library_path record_type throw_detail);
my $ERR     = 'Math::RiceMath::MaterialsOptical::Error';
my $BASE    = 'Math::RiceMath::MaterialsOptical::FFI';
my @NUMBERS = qw(expected found index expected_value found_value);

sub formula_layout {
    my ($type) = @_;
    return map { split /:/smx, $_ } (
        'uint8:formula',            "${type}[2]:range_um",
        "${type}[17]:coefficients", qw(size_t:count opaque:references size_t:references_len)
    );
}

sub material_layout {
    return map { split /:/smx, $_ } qw(opaque:name size_t:name_len uint8:formula opaque:coefficients
        size_t:coefficients_len double[2]:range_um opaque:references size_t:references_len);
}
## no critic (Modules::ProhibitMultiplePackages) -- C records live with their loader
package Math::RiceMath::MaterialsOptical::FFI::Detail;
FFI::Platypus::Record::record_layout_1(
    map { split /:/smx, $_ }
        qw(sint32:code uint32:set uint64:expected uint64:found uint64:index
        double:expected_value double:found_value string(32):field string(128):reason)
);

package Math::RiceMath::MaterialsOptical::FFI::Complex;
FFI::Platypus::Record::record_layout_1( double => 're', double => 'im' );

package Math::RiceMath::MaterialsOptical::FFI::Complex_f32;
FFI::Platypus::Record::record_layout_1( float => 're', float => 'im' );

package Math::RiceMath::MaterialsOptical::FFI::Formula;
FFI::Platypus::Record::record_layout_1(
    Math::RiceMath::MaterialsOptical::FFI::formula_layout('double') );

package Math::RiceMath::MaterialsOptical::FFI::Formula_f32;
FFI::Platypus::Record::record_layout_1(
    Math::RiceMath::MaterialsOptical::FFI::formula_layout('float') );

# OptionalMaterial is flattened; its Material prefix also serves borrowed input calls.
package Math::RiceMath::MaterialsOptical::FFI::Material;
FFI::Platypus::Record::record_layout_1( Math::RiceMath::MaterialsOptical::FFI::material_layout(),
    sint32 => 'present' );

package Math::RiceMath::MaterialsOptical::FFI;
my $FFI;

sub record_type { my ($name) = @_; return "record(${BASE}::$name)*"; }

sub library_path {
    my $file  = 'libricemath_materials_optical_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' );
    my $root  = File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 5 );
    my $built = File::Spec->catfile( $root, 'target', 'release', $file );
    my $env   = $ENV{RICEMATH_MATERIALS_OPTICAL_LIB};
    return $env if defined $env && length $env && -e $env;
    return $built if !defined $env && -e $built;
    my $class = "${ERR}::LibraryNotFound";
    $env //= '(unset)';
    return $class->throw(
        kind_name => 'library_not_found',
        reason    => "library not found: RICEMATH_MATERIALS_OPTICAL_LIB=$env, or $built",
    );
}

sub ffi { return $FFI ||= FFI::Platypus->new( api => 2, lib => library_path() ); }

sub throw_detail {
    my ( $code, $detail ) = @_;
    my %args  = ( status => $code, map { $_ => unpack( 'Z*', $detail->$_ ) } qw(reason field) );
    my $namer = ffi()->function( rm_materialsoptical_error_kind_name => ['sint32'] => 'string' );
    $args{kind_name} = $namer->call($code);
    my $presence = $detail->set;
    for my $i ( 0 .. $#NUMBERS ) {
        my $name = $NUMBERS[$i];
        $args{$name} = $detail->$name if $presence & ( 1 << $i );
    }
    return $ERR->throw(%args);
}

1;
__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::FFI - internal FFI::Platypus plumbing

=cut
