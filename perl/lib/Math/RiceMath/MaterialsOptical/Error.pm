package Math::RiceMath::MaterialsOptical::Error;

use strict;
use warnings;

use Carp qw(croak);

use overload q{""} => \&message, fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value);
my %CLASS_OF = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NullPointer',
    4 => 'Panic',
);

sub new {
    my ( $class, %args ) = @_;
    return bless {%args}, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    croak $class->new(%args);
}

sub throw_status {
    my ( $class, %args ) = @_;
    my $kind = $args{status} & 255;
    my $pos  = $args{status} >> 8;
    my $name = $CLASS_OF{$kind} || 'UnknownError';
    $args{kind}     = $kind;
    $args{position} = $pos ? $pos - 1 : undef;
    my $target = "${class}::${name}";
    return $target->throw(%args);
}

sub message {
    my ($self) = @_;
    my $text = $self->{kind_name} // 'error';
    $text .= " at argument $self->{position}" if defined $self->{position};
    $text .= " ($self->{field})"              if length( $self->{field}  // q{} );
    $text .= ": $self->{reason}"              if length( $self->{reason} // q{} );
    return $text;
}

for my $name (@FIELDS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{$name} = sub { my ($self) = @_; return $self->{$name} };
}

## no critic (Modules::ProhibitMultiplePackages) -- the error family lives in one file
{

    package Math::RiceMath::MaterialsOptical::Error::InvalidInput;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}
{

    package Math::RiceMath::MaterialsOptical::Error::NoValue;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}
{

    package Math::RiceMath::MaterialsOptical::Error::NullPointer;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}
{

    package Math::RiceMath::MaterialsOptical::Error::Panic;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}
{

    package Math::RiceMath::MaterialsOptical::Error::UnknownError;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}
{

    package Math::RiceMath::MaterialsOptical::Error::LibraryNotFound;
    use parent -norequire, 'Math::RiceMath::MaterialsOptical::Error';
}

1;

__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::Error - error classes of the optical materials functions

=head1 DESCRIPTION

A non-zero code of the C library is thrown as an object of one subclass:
C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic> or C<UnknownError>.
C<LibraryNotFound> is thrown when the shared library is missing. The objects
stringify to their message.

=head1 METHODS

C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position>, and the
numbers that the C detail marks as set: C<expected>, C<found>, C<index>,
C<expected_value>, C<found_value>.

=cut
