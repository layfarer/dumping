# Taskboard with Loco

## Run
```sh
cd taskboard
cargo loco start
```

## Test with xh
```sh
xh POST :5150/api/auth/register name=Me email=me@loco.rs password=12341234

TOKEN=$(xh -b POST :5150/api/auth/login email=me@loco.rs password=12341234 | jq -r .token)

xh POST :5150/api/tasks -A bearer -a "$TOKEN" title="Write report"

xh POST :5150/api/tasks/1/completed -A bearer -a "$TOKEN"
```
