{{- define "canon-remote.name" -}}{{ .Release.Name }}-canon-server{{- end -}}
{{- define "canon-remote.image" -}}{{ .Values.canonServer.image.repository }}:{{ .Values.canonServer.image.tag | default .Chart.AppVersion }}{{ with .Values.canonServer.image.digest }}@{{ . }}{{ end }}{{- end -}}
{{- define "canon-remote.forgejoUrl" -}}http://{{ .Release.Name }}-forgejo-http:3000{{- end -}}
{{- define "canon-remote.labels" -}}
app.kubernetes.io/name: canon-server
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/part-of: canon-remote
{{- end -}}
{{/* The volumes every canon-server pod mounts: the settings, the admin token. */}}
{{- define "canon-remote.volumes" -}}
- name: config
  configMap:
    name: {{ include "canon-remote.name" . }}
- name: token
  secret:
    secretName: {{ .Values.canonServer.tokenSecret }}
    {{- /* the post-install hook makes it; the server is up and ready before, so `helm --wait`, Flux and Argo CD finish */}}
    optional: true
{{- end -}}
{{- define "canon-remote.mounts" -}}
- name: config
  mountPath: /etc/canon
  readOnly: true
- name: token
  mountPath: /var/run/canon
  readOnly: true
{{- end -}}
