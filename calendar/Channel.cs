using System;
[assembly:System.Reflection.AssemblyFileVersion("0.8.8.1")]
static partial class Updates {
 internal const string LegacyHash="ACAA8299219F7472361F664E195E8B96CCA7313892CDEBEF3A4B815093321AD9";
 internal const string Repo="eric2100/WinRust-R5-Private";
 internal const string Key="<RSAKeyValue><Modulus>veEGa7X3epsXq/8alDRLyMeanhyjAJF4pvxQRzedKZLVzFi1sZPpCbPfLE3Ft8z5LRFkzID/PyC/kX4QSe54NuvUg2iGp1m9zHtuU4JtctqYRrlAdgGnwv1WutTS2og4Ao00q64LDn3ER+VK6aKUUkHLaUIe5VDVHhJ7jodtWNu7TiI5ChFyarJbvHEC9m8pfzBNcuSLBtNcLvMDXMtQ2IJI1Bj4icWjZu2NwXHUHOMj6F2shj4kQjoeHSa20nGWFUoUDlLC05XIHwLUGrJCCk+KkLneOOAOUte+ozvtD2Ojy+ypfLa3h9GllGOxTmIpp20KwFSwIN3NFNs41fCTBvnAMWv/WJB2j/uS+SmuKpmXjPjm7UTBkNouV3ewp+6Awq+xb5whkOzAFz3GnNrX19v5DKT3iCY1KUnnCGC2VDeqbM4eeq9i2Rd56FxH3y+p1LvoA3u376IHsjJ1HWw/fvs80aQNM2Z1/mo/nhj281zUsAQHT0hDk+Mv1dgp/pz1</Modulus><Exponent>AQAB</Exponent></RSAKeyValue>";
 internal static readonly PrivateVersion Current=new PrivateVersion("0.8.8-1");
}

// Private builds use a numeric revision, never SemVer prerelease ordering.
sealed class PrivateVersion {
 readonly System.Version number;
 readonly bool legacy;
 readonly string label;
 public PrivateVersion(string value){
  if(value==null||value.Length>32)throw new FormatException();
  legacy=value=="5.0.0"||value=="5.0.1"||value=="5.0.2";
  var parts=value.Split('-');
  if(!legacy&&parts.Length!=2)throw new FormatException();
  System.Version parsed;
  if(!System.Version.TryParse(value.Replace('-','.'),out parsed)||parsed.Build<0||parsed.ToString()!=value.Replace('-','.'))throw new FormatException();
  if(!legacy&&(parts[0].Split('.').Length!=3||parsed.Revision<1||parsed.Revision>65535))throw new FormatException();
  number=parsed;label=value;
 }
 public static bool TryParse(string value,out PrivateVersion result){
  try{result=new PrivateVersion(value);return true;}catch(FormatException){result=null;return false;}
 }
 public override string ToString(){return label;}
 public static bool operator <(PrivateVersion a,PrivateVersion b){return a.legacy!=b.legacy?a.legacy:a.number<b.number;}
 public static bool operator >(PrivateVersion a,PrivateVersion b){return b<a;}
 public static bool operator <=(PrivateVersion a,PrivateVersion b){return !(b<a);}
 public static bool operator >=(PrivateVersion a,PrivateVersion b){return !(a<b);}
}
