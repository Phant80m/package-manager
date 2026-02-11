#!/bin/bash

# Define the file name
file="package.index"

# Check if the file exists
if [ ! -f "$file" ]; then
  echo "$file not found!"
  exit 1
fi

# Function to generate random package names and versions
generate_packages() {
  packages=()
  for i in $(seq 1 230); do
    package_name="package-$i"
    version="$(shuf -i 1-10 -n 1).$(shuf -i 0-9 -n 1)-$(shuf -i 1-5 -n 1)"
    packages+=("$package_name-$version")
  done
  echo "${packages[@]}"
}

# Generate packages and append to the file
new_packages=$(generate_packages)
for package in $new_packages; do
  echo "$package" >> "$file"
done

echo "230 packages added to $file."

