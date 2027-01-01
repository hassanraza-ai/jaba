[Code]
// Keep the original type of PATH. Never expand the user's variables.
function OpenEnvKey(Root: LongWord; SubKey: String; Options, Access: LongWord;
  var Key: LongWord): Integer;
  external 'RegOpenKeyExW@advapi32.dll stdcall';
function QueryKind(Key: LongWord; Name: String; Reserved: LongWord;
  var Kind: LongWord; Data, Size: LongWord): Integer;
  external 'RegQueryValueExW@advapi32.dll stdcall';
function CloseEnvKey(Key: LongWord): Integer;
  external 'RegCloseKey@advapi32.dll stdcall';

procedure SetPath(Install: Boolean);
var
  Root, Key, Kind: LongWord;
  Env, Entry, Existing, Updated, Marker: String;
  Items: TArrayOfString;
  I, Found, Count: Integer;
  Ok, HadPath: Boolean;
  Original: AnsiString;
begin
  if IsAdminInstallMode then begin
    Root := HKLM;
    Env := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  end else begin
    Root := HKCU;
    Env := 'Environment';
  end;
  Entry := ExpandConstant('{app}\kit\bin');
  Marker := ExpandConstant('{app}\.jaba-path');
  if (Pos(';', Entry) > 0) or (Pos('%', Entry) > 0) then
    RaiseException('Choose an installation path without percent signs or semicolons.');
  if not Install and not FileExists(Marker) then exit;
  Existing := '';
  Kind := 2;
  HadPath := RegValueExists(Root, Env, 'Path');
  if HadPath then begin
    if not RegQueryStringValue(Root, Env, 'Path', Existing) or
       (OpenEnvKey(Root, Env, 0, 1, Key) <> 0) then
      RaiseException('Cannot read PATH.');
    Ok := QueryKind(Key, 'Path', 0, Kind, 0, 0) = 0;
    CloseEnvKey(Key);
    if not Ok or ((Kind <> 1) and (Kind <> 2)) then
      RaiseException('Cannot determine PATH type.');
  end;
  Items := StringSplit(Existing, [';'], stAll);
  Found := -1;
  for I := 0 to GetArrayLength(Items) - 1 do
    if CompareText(Items[I], Entry) = 0 then Found := I;
  if Install then begin
    if Found >= 0 then exit;
    Updated := Existing;
    if Updated <> '' then Updated := Updated + ';';
    Updated := Updated + Entry;
    if HadPath then Original := 'yes' else Original := 'no';
    if not SaveStringToFile(Marker, Original, False) then
      RaiseException('Cannot record PATH ownership.');
  end else begin
    if Found < 0 then exit;
    Updated := '';
    Count := 0;
    for I := 0 to GetArrayLength(Items) - 1 do
      if I <> Found then begin
        if Count > 0 then Updated := Updated + ';';
        Updated := Updated + Items[I];
        Count := Count + 1;
      end;
  end;
  if not Install and (Updated = '') and LoadStringFromFile(Marker, Original) and (Original = 'no') then
    Ok := RegDeleteValue(Root, Env, 'Path')
  else if Kind = 1 then
    Ok := RegWriteStringValue(Root, Env, 'Path', Updated)
  else
    Ok := RegWriteExpandStringValue(Root, Env, 'Path', Updated);
  if not Ok then RaiseException('Cannot update PATH.');
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssPostInstall then SetPath(True);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then SetPath(False);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Destination: String;
begin
  Result := '';
  Destination := ExpandConstant('{app}');
  if (Pos(';', Destination) > 0) or (Pos('%', Destination) > 0) then
    Result := 'Choose an installation path without percent signs or semicolons.'
  else if DirExists(Destination + '\kit') and
    (not FileExists(Destination + '\unins000.exe') or
     not FileExists(Destination + '\kit\jaba-kit.json')) then
    Result := 'An unrelated directory occupies this location. Choose a new folder.';
end;
